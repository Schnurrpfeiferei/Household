// A house (#257), full screen: your own room to decorate, or a household member's to look around. Decorating places
// owned furniture on the tiles, turns, moves and puts it away, crafts new pieces from the pocket and picks the
// wallpaper and floor. Every change is saved on the server, which checks it.
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Platform, Pressable, ScrollView, View } from 'react-native';

import { lookOf } from '../avatar3d/look';
import { useHub } from '../data/hub';
import { missing, pieceAt, place, spare, type HouseLayout, type HouseResponse, type VisitResponse } from '../features/house';
import { Button, Icon, Text, colors, radius, space, styles } from '../ui/kit';
import { FLOOR_COLOURS, WALLPAPER_COLOURS } from '../world/HouseScene';
import { HouseView } from '../world/HouseView';

const EDGE = Platform.OS === 'web' ? space.s4 : space.s4 + 28;
type Tab = 'furniture' | 'craft' | 'walls';

export function HouseScreen({ owner, onClose }: { owner?: { id: number; name: string }; onClose: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const mine = !owner || owner.id === hub.user.id;
  const [house, setHouse] = useState<HouseResponse | null>(mine ? hub.house.data : null);
  const [visit, setVisit] = useState<VisitResponse | null>(null);
  const [layout, setLayout] = useState<HouseLayout | null>(house?.layout ?? null);
  const [error, setError] = useState<string | null>(null);
  const [decorating, setDecorating] = useState(false);
  const [tab, setTab] = useState<Tab>('furniture');
  // A piece waiting to be placed (from the tray, or one being moved), or a placed piece that is selected.
  const [placing, setPlacing] = useState<{ piece: string; turn: number } | null>(null);
  const [selected, setSelected] = useState(-1);

  useEffect(() => {
    if (mine) {
      void hub.house.load().then(
        () => {
          setHouse(hub.house.data);
          setLayout(hub.house.data?.layout ?? null);
        },
        () => setError(t('house-error-load')),
      );
      void hub.pocket.load().then(() => hub.changed());
    } else if (owner) {
      void hub.house.visit(owner.id).then(
        (v) => {
          setVisit(v);
          setLayout(v.layout);
        },
        () => setError(t('house-error-load')),
      );
    }
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const catalog = house?.catalog ?? [];
  const room = house?.room ?? visit?.room ?? 8;

  /** Shows a layout at once and saves it; the server's answer wins, a refusal goes back. */
  const save = async (next: HouseLayout) => {
    const before = layout;
    setLayout(next);
    setError(null);
    try {
      await hub.house.save(next);
      setHouse(hub.house.data);
    } catch {
      setLayout(before);
      setError(t('house-error-save'));
    }
  };

  const onTile = (x: number, z: number) => {
    if (!mine || !decorating || !layout) return;
    if (placing) {
      const next = place(catalog, room, layout.pieces, { piece: placing.piece, x, z, turn: placing.turn });
      if (!next) return setError(t('house-no-room'));
      setPlacing(null);
      setSelected(next.length - 1);
      void save({ ...layout, pieces: next });
      return;
    }
    setSelected(pieceAt(catalog, room, layout.pieces, x, z));
  };

  const chosen = layout && selected >= 0 ? layout.pieces[selected] : null;
  const without = (i: number) => (layout ? layout.pieces.filter((_, j) => j !== i) : []);
  const turn = () => {
    if (!layout || !chosen) return;
    const rest = without(selected);
    const next = place(catalog, room, rest, { ...chosen, turn: (chosen.turn + 1) % 4 });
    if (!next) return setError(t('house-no-room'));
    setSelected(next.length - 1);
    void save({ ...layout, pieces: next });
  };
  const move = () => {
    if (!layout || !chosen) return;
    setPlacing({ piece: chosen.piece, turn: chosen.turn });
    setSelected(-1);
    void save({ ...layout, pieces: without(selected) });
  };
  const putAway = () => {
    if (!layout || !chosen) return;
    setSelected(-1);
    void save({ ...layout, pieces: without(selected) });
  };
  const craft = async (piece: string) => {
    setError(null);
    try {
      const pocket = await hub.house.craft(piece);
      hub.pocket.data = pocket;
      setHouse(hub.house.data);
      hub.changed();
    } catch {
      setError(t('house-error-craft'));
    }
  };

  const look = hub.avatar.data ? lookOf(hub.avatar.data.look, hub.avatar.data.worn) : undefined;
  const left = house && layout ? spare(house, layout.pieces) : {};
  const pocket = hub.pocket.data?.items ?? [];
  const title = mine ? t('house-title-mine') : t('house-title-of', { name: owner?.name ?? '' });
  const hint = placing ? t('house-place-hint', { piece: t(`house-piece-${placing.piece}`) }) : decorating ? t('house-select-hint') : null;

  return (
    <View style={{ flex: 1, backgroundColor: '#2a2f3d' }}>
      <View style={{ flex: 1 }}>
        {layout ? <HouseView room={room} layout={layout} catalog={catalog} look={mine ? look : undefined} grid={decorating} selected={selected} onTile={onTile} /> : null}
      </View>
      <View pointerEvents="box-none" style={{ position: 'absolute', top: EDGE, left: space.s4, right: space.s4, flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('house-leave')}
          onPress={onClose}
          hitSlop={8}
          style={({ pressed }) => ({ width: 40, height: 40, borderRadius: 20, backgroundColor: 'rgba(255,255,255,0.8)', alignItems: 'center', justifyContent: 'center', opacity: pressed ? 0.7 : 1 })}
        >
          <Icon name="close" size={20} color="#1d2433" />
        </Pressable>
        <Text accessibilityRole="header" style={{ color: '#fff', fontSize: 20, fontWeight: '600', flex: 1 }}>
          {title}
        </Text>
      </View>
      {error ? (
        <Text accessibilityRole="alert" style={{ position: 'absolute', top: EDGE + 48, alignSelf: 'center', color: '#1d2433', backgroundColor: '#ffd9cf', paddingHorizontal: space.s3, paddingVertical: space.s1, borderRadius: 12, overflow: 'hidden' }}>
          {error}
        </Text>
      ) : null}
      {mine && house && layout ? (
        decorating ? (
          <View style={{ backgroundColor: colors.surface, borderTopLeftRadius: radius.large, borderTopRightRadius: radius.large, padding: space.s4, paddingBottom: EDGE + space.s2, gap: space.s3, maxHeight: '48%' }}>
            {hint ? <Text style={styles.meta}>{hint}</Text> : null}
            {chosen ? (
              <View style={[styles.row, { flexWrap: 'wrap' }]}>
                <Text style={[styles.name, { flex: 1 }]}>{t(`house-piece-${chosen.piece}`)}</Text>
                <Button small outline label={t('house-turn')} onPress={turn} />
                <Button small outline label={t('house-move')} onPress={move} />
                <Button small outline label={t('house-put-away')} onPress={putAway} />
              </View>
            ) : null}
            <View style={[styles.row, { gap: space.s2 }]}>
              {(['furniture', 'craft', 'walls'] as Tab[]).map((k) => (
                <Pressable
                  key={k}
                  accessibilityRole="tab"
                  accessibilityState={{ selected: tab === k }}
                  onPress={() => setTab(k)}
                  style={{ paddingHorizontal: space.s3, minHeight: 36, justifyContent: 'center', borderRadius: 18, backgroundColor: tab === k ? colors.inverse : colors.paper }}
                >
                  <Text style={{ color: tab === k ? (colors['on-inverse'] ?? '#fff') : colors.text, fontWeight: '600' }}>{t(`house-tab-${k}`)}</Text>
                </Pressable>
              ))}
              <View style={{ flex: 1 }} />
              <Button
                small
                primary
                label={t('house-done')}
                onPress={() => {
                  setDecorating(false);
                  setPlacing(null);
                  setSelected(-1);
                }}
              />
            </View>
            <ScrollView style={{ flexGrow: 0 }} contentContainerStyle={{ gap: space.s2 }}>
              {tab === 'furniture' ? (
                Object.entries(left).some(([, n]) => n > 0) ? (
                  <View style={[styles.row, { flexWrap: 'wrap', gap: space.s2 }]}>
                    {Object.entries(left)
                      .filter(([, n]) => n > 0)
                      .map(([piece, n]) => (
                        <Pressable
                          key={piece}
                          accessibilityRole="button"
                          accessibilityState={{ selected: placing?.piece === piece }}
                          onPress={() => {
                            setSelected(-1);
                            setPlacing({ piece, turn: 0 });
                          }}
                          style={{ paddingHorizontal: space.s3, minHeight: 40, justifyContent: 'center', borderRadius: 12, borderWidth: 2, borderColor: placing?.piece === piece ? '#ffcf4a' : 'transparent', backgroundColor: colors.paper }}
                        >
                          <Text style={styles.name}>{t('house-piece-count', { piece: t(`house-piece-${piece}`), count: n })}</Text>
                        </Pressable>
                      ))}
                  </View>
                ) : (
                  <Text style={styles.meta}>{t('house-no-spare')}</Text>
                )
              ) : null}
              {tab === 'craft'
                ? house.catalog.map((piece) => {
                    const short = missing(piece, pocket);
                    return (
                      <View key={piece.key} style={[styles.row, { justifyContent: 'space-between' }]}>
                        <View style={{ flex: 1, gap: 2 }}>
                          <Text style={styles.name}>{t(`house-piece-${piece.key}`)}</Text>
                          <Text style={styles.meta}>{piece.recipe.map((r) => t('house-needs', { item: t(`world-item-${r.item}`), count: r.count })).join(' · ')}</Text>
                        </View>
                        <Button small outline={short.length > 0} primary={short.length === 0} disabled={short.length > 0} label={t('house-craft')} onPress={() => void craft(piece.key)} />
                      </View>
                    );
                  })
                : null}
              {tab === 'walls' ? (
                <>
                  <Text style={styles.label}>{t('house-wallpaper')}</Text>
                  <Swatches options={house.wallpapers} colours={WALLPAPER_COLOURS} value={layout.wallpaper} label={(k) => t(`house-wallpaper-${k}`)} onPick={(wallpaper) => void save({ ...layout, wallpaper })} />
                  <Text style={styles.label}>{t('house-floor')}</Text>
                  <Swatches options={house.floors} colours={FLOOR_COLOURS} value={layout.floor} label={(k) => t(`house-floor-${k}`)} onPick={(floor) => void save({ ...layout, floor })} />
                </>
              ) : null}
            </ScrollView>
          </View>
        ) : (
          <Pressable
            accessibilityRole="button"
            onPress={() => setDecorating(true)}
            style={({ pressed }) => ({ position: 'absolute', right: space.s5, bottom: EDGE + space.s5, paddingHorizontal: space.s5, height: 56, borderRadius: 28, backgroundColor: colors.inverse, alignItems: 'center', justifyContent: 'center', opacity: pressed ? 0.8 : 1 })}
          >
            <Text style={{ color: colors['on-inverse'] ?? '#fff', fontWeight: '600' }}>{t('house-decorate')}</Text>
          </Pressable>
        )
      ) : null}
    </View>
  );
}

function Swatches({ options, colours, value, label, onPick }: { options: string[]; colours: Record<string, string>; value: string; label: (key: string) => string; onPick: (key: string) => void }) {
  return (
    <View style={[styles.row, { flexWrap: 'wrap', gap: space.s2 }]}>
      {options.map((k) => (
        <Pressable
          key={k}
          accessibilityRole="radio"
          accessibilityLabel={label(k)}
          accessibilityState={{ checked: value === k }}
          onPress={() => onPick(k)}
          style={{ width: 44, height: 44, borderRadius: 22, backgroundColor: colours[k] ?? '#ccc', borderWidth: value === k ? 3 : 1, borderColor: value === k ? '#ffcf4a' : 'rgba(0,0,0,0.2)' }}
        />
      ))}
    </View>
  );
}
