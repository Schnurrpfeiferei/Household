// The world on the web (#159, #160, #253, #314, #316): the live island edge to edge, with a stick at the bottom left,
// the action button at the bottom right (only next to something to do) and a small close button at the top left.
// The pencil at the top right decorates the town: pick a piece from the tray, tap the ground to place it, tap a
// placed piece to turn, move or remove it. A loading screen covers the island until every model is in. A phone
// shows WorldView.native.tsx until native 3D is measured on a device.
import { lazy, Suspense, useEffect, useMemo, useRef, useState } from 'react';
import type { PocketItem } from '../features/pocket';
import { BottomSheet } from '../ui/design';
import { useTranslation } from 'react-i18next';
import { AccessibilityInfo, Animated, PanResponder, Platform, Pressable, ScrollView, View } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { lookOf } from '../avatar3d/look';
import { canPlace, pieceNear, snap, TOWN_GROUPS, type TownLayout, type TownPiece, type TownResponse } from '../features/town';
import { Button, Icon, Text, colors, radius, space, styles } from '../ui/kit';
import { BITE_WINDOW, biteAfter, caught, fishFor, type Spot, type Water } from './gather';
import type { Place, RegionKey, WorldMap } from './map';
import { LoadingScreen } from './LoadingScreen';
import { useWorldMode } from './mode';
import { stick, type Vec } from './motion';

// three.js is only loaded when the world opens.
const Scene = lazy(() => import('./WorldScene').then((m) => ({ default: m.WorldScene })));

const STICK = 56;

export interface WorldViewProps {
  map: WorldMap;
  look?: AvatarLook;
  worn?: Worn[];
  /** Leaves the world. */
  onClose?: () => void;
  /** The thing in reach was used. */
  onEnter: (place: Place) => void;
  /** Development only: the whole island from high above. */
  aerial?: boolean;
  /** Household members whose houses stand on the plots after the person's own, in plot order. */
  neighbours?: { id: number; name: string }[];
  /** Today's gathering spots, the ones used and what the person holds. */
  spots?: Spot[];
  picked?: ReadonlySet<string>;
  pocket?: PocketItem[];
  /** Takes `item` from `spot`: true when added, false when used today, null when the server could not be reached. */
  onGather?: (spot: string, item: string) => Promise<boolean | null>;
  /** Shows frames per second, for the spike's measurements. */
  showFps?: boolean;
  creature?: string;
  /** The companion's species, drawn as its 3D model when it has one. */
  companion?: string | null;
  /** The kind of a chest that waits, shown in the village. */
  chest?: string | null;
  /** The person's town, to show and decorate; null while it loads or offline. */
  town?: TownResponse | null;
  /** Stores a changed town: false when the server refused it or could not be reached. */
  onSaveTown?: (layout: TownLayout) => Promise<boolean>;
  /** The town is still loading: the island waits behind the loading screen. */
  townLoading?: boolean;
}

/** Room above the controls for a phone's status bar and below for its home indicator. */
const EDGE = Platform.OS === 'web' ? space.s4 : space.s4 + 28;

export function WorldView({ map, look = DEFAULT_LOOK, worn = STARTER_WORN, onClose, onEnter, showFps, aerial, spots, picked, pocket, onGather, neighbours = [], creature = '#f2a65a', companion = null, chest = null, town = null, onSaveTown, townLoading = false }: WorldViewProps) {
  const { t } = useTranslation();
  const [loaded, setLoaded] = useState(0);
  const [ready, setReady] = useState(false);

  // Decorating the town.
  const [pieces, setPieces] = useState<TownPiece[] | null>(town?.layout.pieces ?? null);
  useEffect(() => {
    if (town && !editing) setPieces(town.layout.pieces);
  }, [town]); // eslint-disable-line react-hooks/exhaustive-deps
  const [editing, setEditing] = useState(false);
  const [group, setGroup] = useState<string>(TOWN_GROUPS[0]);
  const [choice, setChoice] = useState<string | null>(null);
  const [selected, setSelected] = useState(-1);
  const [moving, setMoving] = useState(false);
  const shown = useMemo(() => pieces ?? [], [pieces]);
  /** Shows a town at once and stores it; a refusal puts the last one back. */
  const keep = async (next: TownPiece[]) => {
    const before = pieces;
    setPieces(next);
    if (onSaveTown && !(await onSaveTown({ pieces: next }))) {
      setPieces(before);
      setSelected(-1);
      say(t('town-error-save'));
    }
  };
  /** A tap on the ground while decorating; false when it should walk there instead. */
  const onGround = (raw: Vec): boolean => {
    const at = snap(raw);
    if (moving && selected >= 0) {
      const others = shown.filter((_, i) => i !== selected);
      if (!canPlace(map, others, shown[selected].piece, at)) return refuse(t('town-no-room'));
      setMoving(false);
      void keep(shown.map((p, i) => (i === selected ? { ...p, x: at.x, z: at.z } : p)));
      return true;
    }
    const hit = pieceNear(shown, raw);
    if (hit >= 0) {
      setSelected(hit);
      setChoice(null);
      return true;
    }
    if (!choice) {
      setSelected(-1);
      return false;
    }
    if (town && shown.length >= town.max) return refuse(t('town-full'));
    if (!canPlace(map, shown, choice, at)) return refuse(t('town-no-room'));
    const next = [...shown, { piece: choice, x: at.x, z: at.z, turn: 0 }];
    setSelected(next.length - 1);
    void keep(next);
    return true;
  };
  const refuse = (text: string) => {
    say(text);
    return true;
  };
  const turnPiece = () => selected >= 0 && void keep(shown.map((p, i) => (i === selected ? { ...p, turn: (p.turn + 1) % 8 } : p)));
  const removePiece = () => {
    if (selected < 0) return;
    const next = shown.filter((_, i) => i !== selected);
    setSelected(-1);
    setMoving(false);
    void keep(next);
  };
  const stopEditing = () => {
    setEditing(false);
    setChoice(null);
    setSelected(-1);
    setMoving(false);
  };
  const input = useRef<Vec>({ x: 0, z: 0 });
  const [knob, setKnob] = useState({ x: 0, y: 0 });
  const [near, setNear] = useState<Place | null>(null);
  const [bag, setBag] = useState(false);
  // A short line about what just happened ("Got an apple"), under the region's name.
  const [found, setFound] = useState<{ text: string; n: number } | null>(null);
  const said = useRef(new Animated.Value(0)).current;
  const say = (text: string) => setFound((f) => ({ text, n: (f?.n ?? 0) + 1 }));
  useEffect(() => {
    if (!found) return;
    said.setValue(0);
    const show = Animated.sequence([
      Animated.timing(said, { toValue: 1, duration: 250, useNativeDriver: true }),
      Animated.delay(1600),
      Animated.timing(said, { toValue: 0, duration: 500, useNativeDriver: true }),
    ]);
    show.start();
    return () => show.stop();
  }, [found, said]);

  const gather = async (spot: string, item: string) => {
    const added = onGather ? await onGather(spot, item) : null;
    const name = t(`world-item-${item}`);
    say(added === null ? t('world-offline') : added ? t('world-got', { item: name }) : t('world-picked'));
  };

  // Fishing: cast, wait for a bite, press again while it bites.
  const [fishing, setFishing] = useState<{ water: Water; spot: string; castAt: number; biteAt: number; biting: boolean } | null>(null);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  const stopFishing = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
    setFishing(null);
  };
  useEffect(() => () => timers.current.forEach(clearTimeout), []);
  useEffect(() => {
    // Walking away from the water reels the line in.
    if (fishing && (near?.key !== 'fish' || near.water !== fishing.water)) stopFishing();
  }, [near]); // eslint-disable-line react-hooks/exhaustive-deps
  const cast = (water: Water, spot: string) => {
    const castAt = Date.now() / 1000;
    const biteAt = castAt + biteAfter(Math.random());
    setFishing({ water, spot, castAt, biteAt, biting: false });
    timers.current = [
      setTimeout(() => setFishing((f) => (f ? { ...f, biting: true } : f)), (biteAt - castAt) * 1000),
      setTimeout(() => {
        stopFishing();
        say(t('world-fish-late'));
      }, (biteAt - castAt + BITE_WINDOW) * 1000),
    ];
  };
  const reel = () => {
    if (!fishing) return;
    const result = caught(Date.now() / 1000, fishing.biteAt);
    const { water, spot } = fishing;
    stopFishing();
    if (result === 'caught') void gather(spot, fishFor(water, new Date().getHours(), Math.random()));
    else say(t(result === 'early' ? 'world-fish-early' : 'world-fish-late'));
  };
  const act = (place: Place) => {
    if (place.key === 'gather') void gather(place.spot.key, place.spot.item);
    else if (place.key === 'fish') (fishing ? reel() : cast(place.water, place.spot));
    else onEnter(place);
  };
  const actionLabel = (place: Place) =>
    place.key === 'gather'
      ? t(`world-action-gather-${place.spot.kind}`)
      : place.key === 'fish' && fishing
        ? t('world-action-reel')
        : place.key === 'visit'
          ? t('world-action-visit', { name: neighbours[place.plot - 1]?.name ?? '' })
          : t(`world-action-${place.key}`);
  const [fps, setFps] = useState(0);
  const [still, setStill] = useState(false);
  const [mode] = useWorldMode();
  // The name of a region shows for a moment when the avatar walks into it.
  const [region, setRegion] = useState<RegionKey | null>(null);
  const banner = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    if (!region) return;
    banner.setValue(0);
    const show = Animated.sequence([
      Animated.timing(banner, { toValue: 1, duration: 400, useNativeDriver: true }),
      Animated.delay(1800),
      Animated.timing(banner, { toValue: 0, duration: 600, useNativeDriver: true }),
    ]);
    show.start();
    return () => show.stop();
  }, [region, banner]);
  useEffect(() => {
    void AccessibilityInfo.isReduceMotionEnabled().then(setStill);
    const sub = AccessibilityInfo.addEventListener('reduceMotionChanged', setStill);
    return () => sub.remove();
  }, []);

  // Arrow keys and WASD walk too, on a computer.
  useEffect(() => {
    if (typeof document === 'undefined') return;
    const held = new Set<string>();
    const apply = () => {
      const x = (held.has('ArrowRight') || held.has('d') ? 1 : 0) - (held.has('ArrowLeft') || held.has('a') ? 1 : 0);
      const z = (held.has('ArrowDown') || held.has('s') ? 1 : 0) - (held.has('ArrowUp') || held.has('w') ? 1 : 0);
      const l = Math.hypot(x, z) || 1;
      input.current = { x: x / l, z: z / l };
    };
    const down = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA')) return;
      held.add(e.key);
      apply();
    };
    const up = (e: KeyboardEvent) => {
      held.delete(e.key);
      apply();
    };
    document.addEventListener('keydown', down);
    document.addEventListener('keyup', up);
    return () => {
      document.removeEventListener('keydown', down);
      document.removeEventListener('keyup', up);
    };
  }, []);

  const responder = useRef(
    PanResponder.create({
      onStartShouldSetPanResponder: () => true,
      onMoveShouldSetPanResponder: () => true,
      onPanResponderMove: (_, g) => {
        input.current = stick(g.dx, g.dy, STICK);
        const l = Math.hypot(g.dx, g.dy);
        const k = l > STICK ? STICK / l : 1;
        setKnob({ x: g.dx * k, y: g.dy * k });
      },
      onPanResponderRelease: () => {
        input.current = { x: 0, z: 0 };
        setKnob({ x: 0, y: 0 });
      },
      onPanResponderTerminate: () => {
        input.current = { x: 0, z: 0 };
        setKnob({ x: 0, y: 0 });
      },
    }),
  ).current;

  return (
    <View
      accessibilityLabel={t('world-a11y')}
      style={{ flex: 1, overflow: 'hidden', backgroundColor: colors['world-wash'] }}
    >
      <Suspense fallback={<View style={{ flex: 1 }} />}>
        {townLoading ? null : <Scene
          map={map}
          look={lookOf(look, worn)}
          input={input}
          onNear={setNear}
          onRegion={setRegion}
          onFps={showFps ? setFps : undefined}
          still={still || mode === 'calm'}
          saver={mode === 'saver'}
          creature={creature}
          companion={companion}
          hour={new Date().getHours()}
          chest={chest}
          aerial={aerial}
          spots={spots}
          picked={picked}
          neighbours={neighbours.length}
          town={shown}
          editing={editing}
          selected={selected}
          onGround={onGround}
          onProgress={setLoaded}
          onReady={() => setReady(true)}
        />}
      </Suspense>
      <View
        {...responder.panHandlers}
        accessible
        accessibilityRole="adjustable"
        accessibilityLabel={t('world-stick')}
        style={{
          position: 'absolute',
          left: space.s5,
          bottom: EDGE + space.s2,
          width: STICK * 2,
          height: STICK * 2,
          borderRadius: STICK,
          backgroundColor: 'rgba(255,255,255,0.35)',
          alignItems: 'center',
          justifyContent: 'center',
        }}
      >
        <View style={{ width: 48, height: 48, borderRadius: 24, backgroundColor: colors.inverse, opacity: 0.85, transform: [{ translateX: knob.x }, { translateY: knob.y }] }} />
      </View>
      {near && !editing ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={actionLabel(near)}
          onPress={() => act(near)}
          style={({ pressed }) => ({
            position: 'absolute',
            right: space.s5,
            bottom: EDGE + space.s5,
            minWidth: 72,
            height: 72,
            paddingHorizontal: space.s3,
            borderRadius: 36,
            backgroundColor: colors.inverse,
            alignItems: 'center',
            justifyContent: 'center',
            opacity: pressed ? 0.8 : 1,
          })}
        >
          <Text style={{ color: colors['on-inverse'] ?? '#fff', fontWeight: '600' }}>{actionLabel(near)}</Text>
        </Pressable>
      ) : null}
      {region ? (
        <Animated.View
          pointerEvents="none"
          accessibilityLiveRegion="polite"
          style={{ position: 'absolute', top: EDGE, left: 0, right: 0, alignItems: 'center', opacity: banner, transform: [{ translateY: banner.interpolate({ inputRange: [0, 1], outputRange: [-8, 0] }) }] }}
        >
          <Text style={{ color: '#fff', fontSize: 20, fontWeight: '600', textShadowColor: 'rgba(0,0,0,0.45)', textShadowRadius: 6, textShadowOffset: { width: 0, height: 1 } }}>{t(`world-region-${region}`)}</Text>
        </Animated.View>
      ) : null}
      {fishing ? (
        <View pointerEvents="none" style={{ position: 'absolute', top: '38%', left: 0, right: 0, alignItems: 'center' }}>
          <Text accessibilityLiveRegion="assertive" style={{ fontSize: fishing.biting ? 56 : 32, fontWeight: '700', color: fishing.biting ? '#ffcf4a' : '#fff', textShadowColor: 'rgba(0,0,0,0.5)', textShadowRadius: 6 }}>
            {fishing.biting ? t('world-fish-bite') : t('world-fish-wait')}
          </Text>
        </View>
      ) : null}
      {found ? (
        <Animated.View pointerEvents="none" accessibilityLiveRegion="polite" style={{ position: 'absolute', top: EDGE + 34, left: 0, right: 0, alignItems: 'center', opacity: said }}>
          <Text style={{ color: '#1d2433', backgroundColor: 'rgba(255,255,255,0.85)', paddingHorizontal: space.s3, paddingVertical: space.s1, borderRadius: 14, overflow: 'hidden', fontWeight: '600' }}>{found.text}</Text>
        </Animated.View>
      ) : null}
      {pocket ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('world-pocket')}
          onPress={() => setBag(true)}
          hitSlop={8}
          style={({ pressed }) => ({ position: 'absolute', top: EDGE, right: space.s4, width: 40, height: 40, borderRadius: 20, backgroundColor: 'rgba(255,255,255,0.7)', alignItems: 'center', justifyContent: 'center', opacity: pressed ? 0.7 : 1 })}
        >
          <Icon name="bag" size={20} color="#1d2433" />
        </Pressable>
      ) : null}
      {pocket ? (
        <BottomSheet visible={bag} title={t('world-pocket')} onClose={() => setBag(false)} closeLabel={t('action-close')}>
          {pocket.length === 0 ? <Text style={styles.meta}>{t('world-pocket-empty')}</Text> : null}
          {pocket.map((p) => (
            <View key={p.item} style={[styles.row, { justifyContent: 'space-between' }]}>
              <Text style={styles.name}>{t(`world-item-${p.item}`)}</Text>
              <Text style={styles.meta}>{p.count}</Text>
            </View>
          ))}
        </BottomSheet>
      ) : null}
      {onClose ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('world-close')}
          onPress={onClose}
          hitSlop={8}
          style={({ pressed }) => ({
            position: 'absolute',
            top: EDGE,
            left: space.s4,
            width: 40,
            height: 40,
            borderRadius: 20,
            backgroundColor: 'rgba(255,255,255,0.7)',
            alignItems: 'center',
            justifyContent: 'center',
            opacity: pressed ? 0.7 : 1,
          })}
        >
          <Icon name="close" size={20} color="#1d2433" />
        </Pressable>
      ) : null}
      {pieces && onSaveTown && !editing ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('town-edit')}
          onPress={() => setEditing(true)}
          hitSlop={8}
          style={({ pressed }) => ({ position: 'absolute', top: EDGE, right: pocket ? space.s4 + 48 : space.s4, width: 40, height: 40, borderRadius: 20, backgroundColor: 'rgba(255,255,255,0.7)', alignItems: 'center', justifyContent: 'center', opacity: pressed ? 0.7 : 1 })}
        >
          <Icon name="edit" size={20} color="#1d2433" />
        </Pressable>
      ) : null}
      {editing && town ? (
        <View style={{ position: 'absolute', left: 0, right: 0, bottom: 0, backgroundColor: colors.surface, borderTopLeftRadius: radius.large, borderTopRightRadius: radius.large, padding: space.s4, paddingBottom: EDGE, gap: space.s3 }}>
          <Text style={styles.meta}>
            {moving ? t('town-move-hint') : selected >= 0 ? t('town-selected-hint') : choice ? t('town-place-hint', { piece: t(`town-piece-${choice}`) }) : t('town-pick-hint')}
          </Text>
          {selected >= 0 && shown[selected] ? (
            <View style={[styles.row, { flexWrap: 'wrap', gap: space.s2 }]}>
              <Text style={[styles.name, { flex: 1 }]}>{t(`town-piece-${shown[selected].piece}`)}</Text>
              <Button small outline label={t('town-turn')} onPress={turnPiece} />
              <Button small outline label={t('town-move')} onPress={() => setMoving(true)} />
              <Button small outline label={t('town-remove')} onPress={removePiece} />
            </View>
          ) : null}
          <View style={[styles.row, { gap: space.s2 }]}>
            {TOWN_GROUPS.map((g) => (
              <Pressable
                key={g}
                accessibilityRole="tab"
                accessibilityState={{ selected: group === g }}
                onPress={() => setGroup(g)}
                style={{ paddingHorizontal: space.s3, minHeight: 36, justifyContent: 'center', borderRadius: 18, backgroundColor: group === g ? colors.inverse : colors.paper }}
              >
                <Text style={{ color: group === g ? (colors['on-inverse'] ?? '#fff') : colors.text, fontWeight: '600' }}>{t(`town-group-${g}`)}</Text>
              </Pressable>
            ))}
            <View style={{ flex: 1 }} />
            <Button small primary label={t('town-done')} onPress={stopEditing} />
          </View>
          <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: space.s2 }}>
            {town.catalog
              .filter((c) => c.group === group)
              .map((c) => (
                <Pressable
                  key={c.key}
                  accessibilityRole="button"
                  accessibilityState={{ selected: choice === c.key }}
                  onPress={() => {
                    setSelected(-1);
                    setMoving(false);
                    setChoice(choice === c.key ? null : c.key);
                  }}
                  style={{ paddingHorizontal: space.s3, minHeight: 40, justifyContent: 'center', borderRadius: 12, borderWidth: 2, borderColor: choice === c.key ? '#ffcf4a' : 'transparent', backgroundColor: colors.paper }}
                >
                  <Text style={styles.name}>{t(`town-piece-${c.key}`)}</Text>
                </Pressable>
              ))}
          </ScrollView>
          <Text style={styles.meta}>{t('town-count', { count: shown.length, max: town.max })}</Text>
        </View>
      ) : null}
      {showFps ? (
        <View style={{ position: 'absolute', top: EDGE, right: space.s2, paddingHorizontal: space.s2, borderRadius: 8, backgroundColor: 'rgba(0,0,0,0.5)' }}>
          <Text style={{ color: '#fff' }}>{t('world-fps', { fps })}</Text>
        </View>
      ) : null}
      <LoadingScreen ready={ready} progress={loaded} title={t('loading-world')} />
    </View>
  );
}
