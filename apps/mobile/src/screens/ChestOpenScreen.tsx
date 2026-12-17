// Opening chests, on a screen of its own (#232): the chest waits, shakes harder
// and harder, bursts and shows what the server rolled, in front of a night sky.
// On the web the chest and a piece of clothing are live 3D models (chest3d/);
// a phone draws the same stage from pictures. Tap to skip ahead. With "reduce
// motion" on the result simply appears. Several chests open one after another.

import { useCallback, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AccessibilityInfo, Pressable, View, useWindowDimensions } from 'react-native';
import Svg, { Defs, LinearGradient, Rect, Stop } from 'react-native-svg';

import { ChestStage } from '../chest3d/stage';
import type { ChestClock } from '../chest3d/stage.types';
import { useHub } from '../data/hub';
import { openingFrame, totalMs } from '../features/chestOpening';
import { boostKindOf, boostTextKey } from '../features/boosts';
import { ItemPicture } from '../avatar3d/pictures';
import type { Slot } from '../features/avatar';
import { useItemName } from './AvatarEditor';
import { RARITY_COLOR, chestTextKey, creatureTextKey, elementTextKey, type OpenedChest } from '../features/quests';
import { BoostArt } from '../ui/BoostArt';
import { ErrorText, IconButton, Text, radius, space } from '../ui/kit';
import { CreatureArt } from '../ui/CreatureArt';
import { hasCreatureModel } from '../creatures3d/models';
import { hasWorldModel } from '../world/modelFiles';
import { ElementIcon } from '../ui/ElementIcon';

type Waiting = { id: number; key: string };

export function ChestOpenScreen({
  ids,
  onDone,
  onUseBoost,
}: {
  /** The chests to open, or every waiting chest. */
  ids: number[] | 'all';
  /** Leaves the screen. */
  onDone: () => void;
  /** Uses a boost item that just dropped: the caller replaces this screen with the choice of a creature. */
  onUseBoost: (item: string) => void;
}) {
  const { t } = useTranslation();
  const hub = useHub();
  const { rewards } = hub;
  const [queue, setQueue] = useState<Waiting[] | null>(() => pick(rewards.chests, ids));

  // Every waiting chest may not be known yet when the screen opens from the world.
  useEffect(() => {
    void rewards.load().then(() => {
      hub.changed();
      setQueue((q) => (q && q.length ? q : pick(rewards.chests, ids)));
    });
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const refresh = () => {
    void rewards.load().then(() => hub.changed());
    void hub.boosts.load().then(() => hub.changed());
  };
  const leave = () => {
    refresh();
    onDone();
  };

  const current = queue?.[0];
  return (
    <View style={{ flex: 1, backgroundColor: '#0d0b12' }}>
      {current ? (
        <Opening
          key={current.id}
          chestKey={current.key}
          open={() => rewards.open(current.id)}
          waiting={queue.length - 1}
          onClose={leave}
          onNext={() => setQueue((q) => (q && q.length > 1 ? q.slice(1) : q))}
          onUse={(item) => {
            refresh();
            onUseBoost(item);
          }}
          onWear={async (slot, item) => {
            await hub.avatar.wear(slot, item);
            hub.changed();
          }}
        />
      ) : (
        <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center', gap: space.s4, padding: space.s4 }}>
          <Text style={{ color: '#c9c4d6', textAlign: 'center' }}>{t(queue === null ? 'opening-working' : 'chests-empty-title')}</Text>
          <OverlayButton solid label={t('opening-done')} onPress={leave} />
        </View>
      )}
    </View>
  );
}

/** The chests to open, in the order of the list. */
function pick(chests: { id: number; key: string }[], ids: number[] | 'all'): Waiting[] | null {
  const chosen = ids === 'all' ? chests : ids.map((id) => chests.find((c) => c.id === id)).filter((c): c is { id: number; key: string } => !!c);
  return chosen.length ? chosen.map((c) => ({ id: c.id, key: c.key })) : null;
}

function Opening({
  chestKey,
  open,
  waiting,
  onClose,
  onNext,
  onWear,
  onUse,
}: {
  chestKey: string;
  /** Asks the server to open the chest. */
  open: () => Promise<OpenedChest>;
  /** How many more chests wait after this one. */
  waiting: number;
  onClose: () => void;
  onNext: () => void;
  /** Puts a piece of clothing on; the reveal of a clothing chest offers it. */
  onWear: (slot: Slot, item: string) => Promise<void>;
  /** Uses the boost item that dropped. */
  onUse: (item: string) => void;
}) {
  const { t } = useTranslation();
  const itemName = useItemName();
  const { width, height } = useWindowDimensions();
  const [result, setResult] = useState<OpenedChest | null>(null);
  const [failed, setFailed] = useState(false);
  const [reduced, setReduced] = useState(false);
  const [wearing, setWearing] = useState<'idle' | 'busy' | 'done' | 'failed'>('idle');
  // Whether the stage is flat (no 3D), so the reward is drawn here instead.
  const [flat, setFlat] = useState(true);
  const [now, setNow] = useState(0);
  const answeredAt = useRef<number | null>(null);
  const skipped = useRef(0);
  const clock = useRef<ChestClock>({ t: null, rarity: 'common', color: RARITY_COLOR.common, still: false });

  useEffect(() => {
    void AccessibilityInfo.isReduceMotionEnabled().then(setReduced);
  }, []);

  useEffect(() => {
    let alive = true;
    open().then(
      (r) => {
        if (!alive) return;
        answeredAt.current = Date.now();
        setResult(r);
      },
      () => alive && setFailed(true),
    );
    return () => {
      alive = false;
    };
    // The chest is opened once per mount; the parent mounts this again for the next one.
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  // Drives the clock: before the answer the chest idles, after it the timeline runs.
  useEffect(() => {
    let frame = 0;
    const tick = () => {
      setNow(Date.now());
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, []);

  const rarity = result?.rarity ?? 'common';
  const sinceAnswer = result && answeredAt.current !== null ? now - answeredAt.current + skipped.current : 0;
  const t0 = result ? (reduced ? totalMs(rarity) + 4000 : sinceAnswer) : null;
  const frame = openingFrame(t0 ?? 0, rarity);
  const finished = !!result && frame.banner >= 1;
  const color = RARITY_COLOR[rarity];
  clock.current = { t: t0, rarity, color, still: reduced };

  const view = Math.min(width, height * 0.62, 420);
  const skip = () => {
    if (result && !finished) skipped.current += totalMs(rarity) + 4000;
  };

  const clothing = result?.kind === 'clothing' && result.item ? { key: result.item, slot: (result.slot ?? 'top') as Slot } : null;
  const boost = result?.kind === 'boost' && result.item ? result.item : null;
  const duplicate = !!result && !clothing && !boost && !result.is_new;
  // A creature with a model rises out of the chest in 3D; the others are drawn flat on top.
  const creature3d = result && !clothing && !boost && hasCreatureModel(result.species) ? result.species : null;
  const boost3d = boost && hasWorldModel(boost) ? boost : null;
  const name = result ? (clothing ? itemName(clothing.key) : boost ? t(boostTextKey(boost)) : t(creatureTextKey(result.species))) : '';
  const rarityName = result ? t(`rarity-${result.rarity}`) : '';
  const burst = result ? { seed: result.chest * 7919 + result.species.length, rarity, color } : null;
  const onFlat = useCallback((value: boolean) => setFlat(value), []);

  return (
    <Pressable accessible={false} onPress={skip} style={{ flex: 1 }}>
      <View
        style={{ flex: 1 }}
        accessible
        accessibilityRole="image"
        accessibilityLabel={result && frame.phase === 'reveal' ? t('creature-a11y', { name, rarity: rarityName }) : t(chestTextKey(chestKey))}
      >
        <ChestStage kind={chestKey} clock={clock} item={clothing?.key ?? null} creature={creature3d} boost={boost3d} burst={burst} onFlat={onFlat} />
      </View>

      {/* The reward the stage does not draw in 3D: boost items and creatures without a model, and all on a flat stage. */}
      {result && frame.phase === 'reveal' && (flat || (!clothing && !creature3d && !boost3d)) ? (
        <View pointerEvents="none" style={{ position: 'absolute', top: 0, left: 0, right: 0, height: height * 0.46, alignItems: 'center', justifyContent: 'center' }}>
          <View
            style={{ opacity: frame.creature.opacity, transform: [{ scale: frame.creature.scale }, { translateY: finished && !reduced ? Math.sin(now / 420) * 3 : 0 }] }}
          >
            {clothing ? (
              <ItemPicture item={clothing.key} size={view * 0.45} />
            ) : boost ? (
              <BoostArt kind={boostKindOf(boost)} rarity={result.rarity} size={view * 0.55} />
            ) : (
              <CreatureArt species={result.species} rarity={result.rarity} size={view * 0.7} />
            )}
          </View>
        </View>
      ) : null}

      {/* Darker towards the bottom, so the texts read on any light. */}
      <Svg pointerEvents="none" width="100%" height={height * 0.42} style={{ position: 'absolute', left: 0, right: 0, bottom: 0 }} viewBox="0 0 10 10" preserveAspectRatio="none">
        <Defs>
          <LinearGradient id="shade" x1="0" y1="0" x2="0" y2="1">
            <Stop offset="0" stopColor="#0d0b12" stopOpacity={0} />
            <Stop offset="0.45" stopColor="#0d0b12" stopOpacity={0.7} />
            <Stop offset="1" stopColor="#0d0b12" stopOpacity={0.92} />
          </LinearGradient>
        </Defs>
        <Rect x={0} y={0} width={10} height={10} fill="url(#shade)" />
      </Svg>

      {/* The flash of the burst. */}
      <View pointerEvents="none" style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: '#fff', opacity: frame.flash * 0.9 }} />

      <View style={{ position: 'absolute', top: space.s4, right: space.s3 }}>
        <View style={{ borderRadius: radius.pill, backgroundColor: 'rgba(255,255,255,0.85)' }}>
          <IconButton icon="close" label={t('action-close')} onPress={onClose} />
        </View>
      </View>

      <View style={{ position: 'absolute', left: 0, right: 0, bottom: 0, paddingBottom: space.s6 }}>
          <View style={{ minHeight: 150, alignItems: 'center', gap: space.s2, paddingHorizontal: space.s4, opacity: result ? frame.banner : 1 }}>
            {failed ? (
              <>
                <ErrorText>{t('opening-error')}</ErrorText>
                <OverlayButton solid label={t('action-dismiss')} onPress={onClose} />
              </>
            ) : result ? (
              <>
                <Text accessibilityRole="header" style={{ color, fontSize: 15, fontWeight: '800', letterSpacing: 3, textTransform: 'uppercase' }} accessibilityLiveRegion="polite">
                  {rarityName}
                  {result.is_new ? `  ·  ${t('creature-new')}` : ''}
                </Text>
                <Text style={{ color: '#fff', fontSize: 30, fontWeight: '700', textAlign: 'center' }}>{name}</Text>
                {clothing || boost ? null : (
                <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s1 }}>
                  <ElementIcon element={result.element} size={18} />
                  <Text style={{ color: '#c9c4d6', fontWeight: '600' }}>{t(elementTextKey(result.element))}</Text>
                </View>
                )}
                <Text style={{ color: '#c9c4d6' }}>{result.is_new ? t(clothing ? 'opening-first-item' : boost ? 'opening-first-boost' : 'opening-first') : t('creature-count', { count: result.count })}</Text>
                {duplicate ? (
                  <View style={{ alignItems: 'center', gap: space.s1 }} accessibilityLiveRegion="polite">
                    <Text style={{ color: '#fff', fontWeight: '700' }}>{t('opening-duplicate')}</Text>
                    <Text style={{ color: '#fff', fontWeight: '700' }}>
                      {result.experience_gained > 0 ? t('opening-experience', { count: result.experience_gained }) : t('opening-maxed')}
                      {result.leveled_up ? `  ·  ${t('opening-level-up', { level: result.level })}` : ''}
                    </Text>
                    <Text style={{ color: '#c9c4d6' }}>
                      {result.next_level_experience === null
                        ? t('opening-progress-max', { level: result.level })
                        : t('opening-progress', { level: result.level, current: result.experience, next: result.next_level_experience })}
                    </Text>
                    <View style={{ width: 180, height: 8, borderRadius: radius.pill, backgroundColor: 'rgba(255,255,255,0.25)', overflow: 'hidden' }}>
                      <View
                        style={{
                          height: 8,
                          backgroundColor: '#fff',
                          width: `${Math.round((result.next_level_experience ? Math.min(1, result.experience / result.next_level_experience) : 1) * 100)}%`,
                        }}
                      />
                    </View>
                  </View>
                ) : null}
                {finished && boost && onUse ? <OverlayButton solid label={t('opening-use-now')} onPress={() => onUse(boost)} /> : null}
                {finished && clothing && onWear ? (
                  <OverlayButton
                    solid
                    label={wearing === 'done' ? t('opening-wearing') : t('opening-wear')}
                    onPress={() => {
                      if (wearing === 'busy' || wearing === 'done') return;
                      setWearing('busy');
                      onWear(clothing.slot, clothing.key).then(
                        () => setWearing('done'),
                        () => setWearing('failed'),
                      );
                    }}
                  />
                ) : null}
                {wearing === 'failed' ? <ErrorText>{t('opening-wear-error')}</ErrorText> : null}
                {finished ? (
                  <View style={{ flexDirection: 'row', gap: space.s3, marginTop: space.s2 }}>
                    {waiting > 0 ? <OverlayButton solid label={t('opening-next', { count: waiting })} onPress={onNext} /> : null}
                    <OverlayButton solid={waiting === 0} label={t('opening-done')} onPress={onClose} />
                  </View>
                ) : null}
              </>
            ) : (
              <Text style={{ color: '#c9c4d6' }}>{t('opening-working')}</Text>
            )}
          </View>
      </View>
    </Pressable>
  );
}

/** A button for the dark stage: light on dark, whatever the app's colour scheme is. */
function OverlayButton({ label, onPress, solid }: { label: string; onPress: () => void; solid?: boolean }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      onPress={onPress}
      style={({ pressed }) => ({
        minHeight: 48,
        justifyContent: 'center',
        paddingHorizontal: space.s4,
        borderRadius: radius.pill,
        backgroundColor: solid ? '#fff' : 'transparent',
        borderWidth: 1.5,
        borderColor: '#fff',
        transform: [{ scale: pressed ? 0.97 : 1 }],
      })}
    >
      <Text style={{ color: solid ? '#0d0b12' : '#fff', fontWeight: '700' }}>{label}</Text>
    </Pressable>
  );
}
