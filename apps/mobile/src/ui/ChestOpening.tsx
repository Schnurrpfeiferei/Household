// The opening of a chest: it shakes harder and harder, bursts, throws
// confetti and shows the creature the server rolled. Tap to skip ahead. With
// "reduce motion" on the result simply appears.

import { useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AccessibilityInfo, Modal, Pressable, View, useWindowDimensions } from 'react-native';
import Svg, { Circle, Defs, G, RadialGradient, Rect, Stop } from 'react-native-svg';

import { openingFrame, particleAt, particles, confettiPalette, totalMs } from '../features/chestOpening';
import { boostKindOf, boostTextKey } from '../features/boosts';
import { AvatarPicture, ItemPicture } from '../avatar3d/pictures';
import { DEFAULT_LOOK, type AvatarLook, type Slot, type Worn } from '../features/avatar';
import { useItemName } from '../screens/AvatarEditor';
import { RARITY_COLOR, chestTextKey, creatureTextKey, elementTextKey, type OpenedChest } from '../features/quests';
import { BoostArt } from './BoostArt';
import { ErrorText, Text, radius, space } from './kit';
import { ChestArt, CreatureArt } from './CreatureArt';
import { ElementIcon } from './ElementIcon';

export function ChestOpening({
  chestKey,
  open,
  waiting,
  onClose,
  onNext,
  look = DEFAULT_LOOK,
  worn,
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
  /** The person's colours and what they wear, to show a new piece of clothing on. */
  look?: AvatarLook;
  worn?: Worn[];
  /** Puts a piece of clothing on; the reveal of a clothing chest offers it. */
  onWear?: (slot: Slot, item: string) => Promise<void>;
  /** Uses the boost item that dropped; the parent closes this and opens the choice of a creature. */
  onUse?: (item: string) => void;
}) {
  const { t } = useTranslation();
  const itemName = useItemName();
  const { width, height } = useWindowDimensions();
  const [result, setResult] = useState<OpenedChest | null>(null);
  const [failed, setFailed] = useState(false);
  const [reduced, setReduced] = useState(false);
  const [wearing, setWearing] = useState<'idle' | 'busy' | 'done' | 'failed'>('idle');
  const [now, setNow] = useState(0);
  const answeredAt = useRef<number | null>(null);
  const skipped = useRef(0);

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

  // Drives the clock: before the answer the chest rocks gently, after it the timeline runs.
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
  const t0 = result ? (reduced ? totalMs(rarity) + 1000 : sinceAnswer) : 0;
  const frame = openingFrame(result ? t0 : 0, rarity);
  const finished = !!result && frame.banner >= 1;
  const color = RARITY_COLOR[rarity];
  const pieces = useMemo(() => (result ? particles(result.chest * 7919 + result.species.length, rarity) : []), [result, rarity]);
  const palette = confettiPalette(rarity, color);

  const waitingRock = result ? null : { rotation: Math.sin(now / 90) * 4, x: Math.sin(now / 60) * 1.5 };
  const view = Math.min(width, height * 0.62, 420);
  const unit = view / 100;
  const chestSize = view * 0.62;

  const skip = () => {
    if (result && !finished) skipped.current += totalMs(rarity);
  };

  const clothing = result?.kind === 'clothing' && result.item ? { key: result.item, slot: (result.slot ?? 'top') as Slot } : null;
  const boost = result?.kind === 'boost' && result.item ? result.item : null;
  const duplicate = !!result && !clothing && !boost && !result.is_new;
  const name = result ? (clothing ? itemName(clothing.key) : boost ? t(boostTextKey(boost)) : t(creatureTextKey(result.species))) : '';
  const rarityName = result ? t(`rarity-${result.rarity}`) : '';

  return (
    <Modal visible transparent animationType="fade" onRequestClose={onClose} accessibilityViewIsModal>
      <Pressable
        accessible={false}
        onPress={skip}
        style={{ flex: 1, backgroundColor: '#0d0b12', alignItems: 'center', justifyContent: 'center' }}
      >
        {/* Light behind the chest, white at first and the colour of the rarity at the end. */}
        <View pointerEvents="none" style={{ position: 'absolute', width: view * 1.6, height: view * 1.6, opacity: frame.glow }}>
          <Svg width="100%" height="100%" viewBox="0 0 100 100">
            <Defs>
              <RadialGradient id="glow" cx="50%" cy="50%" r="50%">
                <Stop offset="0%" stopColor={frame.tell > 0.05 ? color : '#fff6d6'} stopOpacity={0.85} />
                <Stop offset="100%" stopColor={frame.tell > 0.05 ? color : '#fff6d6'} stopOpacity={0} />
              </RadialGradient>
            </Defs>
            <Circle cx={50} cy={50} r={50} fill="url(#glow)" />
          </Svg>
        </View>

        <View style={{ width: view, height: view, alignItems: 'center', justifyContent: 'center' }} accessibilityElementsHidden={!!result}>
          {frame.phase !== 'reveal' || frame.creature.scale < 0.15 ? (
            <View
              style={{
                transform: [
                  { translateX: (waitingRock?.x ?? frame.shake.x) * unit },
                  { translateY: frame.shake.y * unit },
                  { rotate: `${waitingRock?.rotation ?? frame.shake.rotation}deg` },
                ],
              }}
              accessibilityLabel={t(chestTextKey(chestKey))}
            >
              <ChestArt kind={chestKey} lid={frame.lid} size={chestSize} />
            </View>
          ) : null}

          {result && frame.phase !== 'charge' ? (
            <View pointerEvents="none" style={{ position: 'absolute', width: view, height: view }}>
              <Svg width="100%" height="100%" viewBox="-50 -50 100 100">
                <G>
                  {pieces.map((p, i) => {
                    const at = particleAt(p, frame.burstSeconds);
                    const fill = palette[p.color % palette.length];
                    return p.round ? (
                      <Circle key={i} cx={at.x} cy={at.y - 4} r={p.size} fill={fill} opacity={at.opacity} />
                    ) : (
                      <Rect
                        key={i}
                        x={at.x - p.size}
                        y={at.y - 4 - p.size / 2}
                        width={p.size * 2}
                        height={p.size}
                        fill={fill}
                        opacity={at.opacity}
                        rotation={at.rotation}
                        origin={`${at.x}, ${at.y - 4}`}
                      />
                    );
                  })}
                </G>
              </Svg>
            </View>
          ) : null}

          {result && frame.phase === 'reveal' ? (
            <View
              style={{ position: 'absolute', opacity: frame.creature.opacity, transform: [{ scale: frame.creature.scale }, { translateY: finished ? Math.sin(now / 420) * 3 : 0 }] }}
              accessible
              accessibilityRole="image"
              accessibilityLabel={t('creature-a11y', { name, rarity: rarityName })}
            >
              {clothing ? (
                // The new piece on its own, and the person wearing it.
                <View style={{ alignItems: 'center', gap: space.s2 }}>
                  <ItemPicture item={clothing.key} size={view * 0.4} />
                  <AvatarPicture look={look} worn={[...(worn ?? []).filter((w) => w.slot !== clothing.slot), { slot: clothing.slot, item: clothing.key }]} size={view * 0.3} />
                </View>
              ) : boost ? (
                <BoostArt kind={boostKindOf(boost)} rarity={result.rarity} size={view * 0.6} />
              ) : (
                <CreatureArt species={result.species} rarity={result.rarity} size={view * 0.8} />
              )}
            </View>
          ) : null}
        </View>

        {/* The flash of the burst. */}
        <View pointerEvents="none" style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: '#fff', opacity: frame.flash * 0.9 }} />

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
      </Pressable>
    </Modal>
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
