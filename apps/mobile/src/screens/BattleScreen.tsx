// A creature battle (#260), on a full screen of its own. The foe stands at the
// top, the person's creature at the bottom, the actions sit in thumb reach.
// Each turn the server answers with what happened; the screen plays it back
// one event at a time (at once with "reduce motion"). On the web the arena is
// 3D (battle3d): the dungeon's gate, both creatures as animated models, and an
// attack with effects for every event; phones draw the creatures flat.

import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';
import Svg, { Defs, Ellipse, LinearGradient, Rect, Stop } from 'react-native-svg';

import { ApiError } from '../api/client';
import { BattleStage } from '../battle3d/stage';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import {
  ACTIONS,
  FOCUS_MAX,
  actionState,
  activeOf,
  dungeonTextKey,
  effectTextKey,
  eventText,
  healthRatio,
  playback,
  swapTargets,
  type Action,
  type ActionKind,
  type Battle,
  type Fighter,
} from '../features/battle';
import { chestTextKey, creatureTextKey } from '../features/quests';
import { BottomSheet } from '../ui/design';
import { ChestArt, CreatureArt } from '../ui/CreatureArt';
import { ELEMENT_COLOR, ElementIcon } from '../ui/ElementIcon';
import { Button, ErrorText, IconButton, Text, radius, space } from '../ui/kit';
import { useReducedMotion } from '../ui/motion';

/** The sky of each dungeon's placeholder arena: top and bottom colours. */
const ARENA: Record<string, [string, string]> = {
  mossy_burrow: ['#1f3b2a', '#5d7c3a'],
  tide_cave: ['#0f2a44', '#2f6f8f'],
  ember_hollow: ['#3a140c', '#a3471c'],
  sky_spire: ['#2b3a67', '#a7b8e8'],
  night_garden: ['#120d26', '#4b2f6b'],
};
const STEP_MS = 520;
const LIGHT = '#fbf7ef';

export function BattleScreen({ battleId, initial, onLeave, onChest }: { battleId: number; initial?: Battle; onLeave: () => void; onChest: (id: number) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const reduced = useReducedMotion();
  const [battle, setBattle] = useState<Battle | null>(initial ?? null);
  const [shown, setShown] = useState<Battle | null>(initial ?? null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [swap, setSwap] = useState(false);
  // On the web the arena is 3D and the creatures are drawn there; the flat pictures stand in until it is ready.
  const [flat, setFlat] = useState(true);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);

  useEffect(() => {
    if (!initial) {
      void hub.battles
        .get(battleId)
        .then((b) => {
          setBattle(b);
          setShown(b);
        })
        .catch((e) => setError(describe(e, t, 'battle-load-failed')));
    }
    return () => timers.current.forEach(clearTimeout);
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const play = (before: Battle, after: Battle) => {
    timers.current.forEach(clearTimeout);
    const frames = playback(before, after);
    if (reduced) {
      setShown(after);
      return;
    }
    timers.current = frames.map((f, i) => setTimeout(() => setShown(f), i * STEP_MS));
  };

  const act = async (action: Action) => {
    if (!battle || busy) return;
    setSwap(false);
    setBusy(true);
    setError(null);
    try {
      const next = await hub.battles.act(battle, action);
      setBattle(next);
      play(battle, next);
      if (next.outcome) {
        void hub.battles.load().then(() => hub.changed());
        void hub.rewards.load().then(() => hub.changed());
      }
    } catch (e) {
      // Another device played this turn: show the battle as it is now.
      if (e instanceof ApiError && e.code === 'stale_turn') {
        const now = await hub.battles.get(battle.id).catch(() => null);
        if (now) {
          setBattle(now);
          setShown(now);
          return;
        }
      }
      setError(describe(e, t, 'battle-turn-failed'));
    } finally {
      setBusy(false);
    }
  };

  const flee = async () => {
    if (battle && !battle.outcome) await hub.battles.flee(battle.id).catch(() => null);
    void hub.battles.load().then(() => hub.changed());
    onLeave();
  };

  const [top, bottom] = ARENA[battle?.dungeon ?? ''] ?? ['#20232a', '#596273'];
  const playing = shown !== battle;
  const last = shown?.events[shown.events.length - 1];
  const log = last && shown ? eventLine(last, shown) : null;

  return (
    <View style={{ flex: 1, backgroundColor: top }}>
      <Svg style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0 }} width="100%" height="100%" preserveAspectRatio="none">
        <Defs>
          <LinearGradient id="arena-sky" x1="0" y1="0" x2="0" y2="1">
            <Stop offset="0" stopColor={top} />
            <Stop offset="1" stopColor={bottom} />
          </LinearGradient>
        </Defs>
        <Rect x="0" y="0" width="100%" height="100%" fill="url(#arena-sky)" />
        <Ellipse cx="70%" cy="34%" rx="28%" ry="4%" fill="#000" opacity={0.18} />
        <Ellipse cx="30%" cy="66%" rx="32%" ry="5%" fill="#000" opacity={0.2} />
      </Svg>
      {shown ? (
        <BattleStage
          dungeon={shown.dungeon}
          you={arenaFighter(shown.you)}
          foe={arenaFighter(shown.foe)}
          event={last ? { at: shown.events.length, event: last } : null}
          still={reduced}
          onFlat={setFlat}
        />
      ) : null}

      <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2, padding: space.s3 }}>
        <IconButton icon="close" label={t('battle-flee')} onPress={() => void flee()} />
        <Text style={{ color: LIGHT, fontWeight: '600', flex: 1 }}>
          {battle ? `${t(dungeonTextKey(battle.dungeon))} · ${t('dungeon-floor', { number: battle.floor })}` : ''}
        </Text>
        {battle ? <Text style={{ color: LIGHT, opacity: 0.8 }}>{t('battle-turn', { number: battle.turn })}</Text> : null}
      </View>

      {shown ? (
        <View style={{ flex: 1, justifyContent: 'space-between', paddingHorizontal: space.s4 }}>
          <Side side={shown.foe} align="right" hit={hitOn(last, 1)} pictures={flat} />
          <View accessibilityLiveRegion="polite" style={{ minHeight: 48, alignItems: 'center', justifyContent: 'center' }}>
            {log ? <Text style={{ color: LIGHT, textAlign: 'center', fontWeight: '600' }}>{log}</Text> : null}
          </View>
          <Side side={shown.you} align="left" hit={hitOn(last, 0)} pictures={flat} />
        </View>
      ) : (
        <View style={{ flex: 1 }} />
      )}

      <View style={{ paddingHorizontal: space.s4, paddingTop: space.s3, paddingBottom: space.s4, gap: space.s2, backgroundColor: '#00000055' }}>
        {error ? <ErrorText>{error}</ErrorText> : null}
        {battle?.outcome && !playing ? (
          <End battle={battle} onLeave={onLeave} onChest={onChest} />
        ) : battle ? (
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
            {ACTIONS.map((kind) => (
              <ActionButton key={kind} kind={kind} battle={battle} disabled={busy || playing} onPress={() => void act({ kind })} />
            ))}
            <ActionButton kind="swap" battle={battle} disabled={busy || playing} onPress={() => setSwap(true)} />
          </View>
        ) : null}
      </View>

      {battle ? (
        <BottomSheet visible={swap} title={t('battle-swap-title')} closeLabel={t('action-close')} onClose={() => setSwap(false)}>
          {swapTargets(battle).map((i) => {
            const f = battle.you.fighters[i];
            return (
              <Pressable
                key={i}
                accessibilityRole="button"
                accessibilityLabel={`${t(creatureTextKey(f.species))}, ${t('battle-health', { health: f.health, max: f.max_health })}`}
                onPress={() => void act({ kind: 'swap', to: i })}
                style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, paddingVertical: space.s2 }}
              >
                <CreatureArt species={f.species} rarity="common" size={48} />
                <View style={{ flex: 1, gap: 4 }}>
                  <Text style={{ fontWeight: '600' }}>{t(creatureTextKey(f.species))}</Text>
                  <HealthBar fighter={f} />
                </View>
              </Pressable>
            );
          })}
        </BottomSheet>
      ) : null}
    </View>
  );

  function eventLine(e: Battle['events'][number], b: Battle): string {
    const { key, values } = eventText(e, b);
    const effect = effectTextKey(e);
    const line = t(key, { ...values, who: t(creatureTextKey(String(values.who))), target: t(creatureTextKey(String(values.target))) });
    return effect ? `${line} ${t(effect)}` : line;
  }
}

/** Whether the last event hit the creature in front on `side`. */
const hitOn = (e: Battle['events'][number] | undefined, side: number) => !!e && e.target !== null && e.side !== side && e.damage > 0;

/** The creature in front on a side, as the 3D arena draws it. */
const arenaFighter = (side: Battle['you']) => {
  const f = activeOf(side);
  return { species: f.species, element: f.element, boss: f.boss, down: f.health === 0 };
};

/** A side's card: name, health and focus, and the creature's picture when the arena is flat. */
function Side({ side, align, hit, pictures }: { side: Battle['you']; align: 'left' | 'right'; hit: boolean; pictures: boolean }) {
  const { t } = useTranslation();
  const f = activeOf(side);
  const right = align === 'right';
  return (
    <View style={{ flexDirection: right ? 'row-reverse' : 'row', alignItems: 'center', gap: space.s3 }}>
      {pictures ? (
        <View style={{ opacity: f.health === 0 ? 0.3 : 1, transform: [{ scale: f.boss ? 1.25 : 1 }, { translateX: hit ? (right ? 6 : -6) : 0 }] }}>
          <CreatureArt species={f.species} rarity={f.boss ? 'legendary' : 'common'} size={right ? 96 : 112} />
        </View>
      ) : (
        // The 3D creature stands on this side of the card.
        <View style={{ width: right ? 96 : 112 }} />
      )}
      <View style={{ flex: 1, gap: 6, padding: space.s2, borderRadius: radius.medium, backgroundColor: '#00000066' }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2 }}>
          <ElementIcon element={f.element} size={16} />
          <Text style={{ color: LIGHT, fontWeight: '700', flexShrink: 1 }} numberOfLines={1}>
            {t(creatureTextKey(f.species))}
          </Text>
          <Text style={{ color: LIGHT, opacity: 0.8 }}>{f.boss ? t('dungeon-boss-level', { level: f.level }) : t('creature-level', { level: f.level })}</Text>
        </View>
        <HealthBar fighter={f} />
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }} accessibilityLabel={t('battle-focus', { focus: f.focus, max: FOCUS_MAX })}>
          {Array.from({ length: FOCUS_MAX }, (_, i) => (
            <View key={i} style={{ width: 12, height: 12, borderRadius: 6, borderWidth: 1.5, borderColor: LIGHT, backgroundColor: i < f.focus ? '#f5c542' : 'transparent' }} />
          ))}
          <Text style={{ color: LIGHT, opacity: 0.8, marginLeft: 4, fontSize: 12 }}>{t('battle-team-left', { left: side.fighters.filter((x) => x.health > 0).length })}</Text>
        </View>
      </View>
    </View>
  );
}

function HealthBar({ fighter }: { fighter: Fighter }) {
  const { t } = useTranslation();
  const ratio = healthRatio(fighter);
  const tone = ratio > 0.5 ? '#3fa34d' : ratio > 0.2 ? '#e0a526' : '#d9480f';
  return (
    <View accessible accessibilityLabel={t('battle-health', { health: fighter.health, max: fighter.max_health })} style={{ height: 10, borderRadius: 5, backgroundColor: '#ffffff33', overflow: 'hidden' }}>
      <View style={{ width: `${ratio * 100}%`, height: '100%', backgroundColor: tone }} />
    </View>
  );
}

function ActionButton({ kind, battle, disabled, onPress }: { kind: ActionKind; battle: Battle; disabled: boolean; onPress: () => void }) {
  const { t } = useTranslation();
  const state = actionState(battle, kind);
  const me = activeOf(battle.you);
  const off = disabled || !state.ok;
  const tone = kind === 'burst' ? ELEMENT_COLOR[me.element as keyof typeof ELEMENT_COLOR] ?? ELEMENT_COLOR.unknown : kind === 'heart' ? '#c2255c' : '#fbf7ef22';
  const note = state.reason ? t(state.reason, { turns: me.cooldown }) : t(`battle-action-${kind}-note`);
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled: off }}
      accessibilityLabel={`${t(`battle-action-${kind}`)}. ${note}`}
      disabled={off}
      onPress={onPress}
      style={({ pressed }) => ({
        flexBasis: kind === 'swap' ? '100%' : '48%',
        flexGrow: 1,
        minHeight: kind === 'swap' ? 44 : 56,
        flexDirection: kind === 'swap' ? 'row' : 'column',
        alignItems: kind === 'swap' ? 'center' : 'stretch',
        gap: kind === 'swap' ? space.s2 : 0,
        justifyContent: 'center',
        paddingHorizontal: space.s3,
        borderRadius: radius.medium,
        backgroundColor: tone,
        borderWidth: 1.5,
        borderColor: '#fbf7ef55',
        opacity: off ? 0.45 : 1,
        transform: [{ scale: pressed ? 0.97 : 1 }],
      })}
    >
      <Text style={{ color: LIGHT, fontWeight: '700' }}>{t(`battle-action-${kind}`)}</Text>
      <Text style={{ color: LIGHT, opacity: 0.85, fontSize: 12 }} numberOfLines={1}>
        {note}
      </Text>
    </Pressable>
  );
}

function End({ battle, onLeave, onChest }: { battle: Battle; onLeave: () => void; onChest: (id: number) => void }) {
  const { t } = useTranslation();
  const outcome = battle.outcome ?? 'fled';
  return (
    <View style={{ gap: space.s3, alignItems: 'center' }} accessibilityLiveRegion="polite">
      <Text style={{ color: LIGHT, fontSize: 24, fontWeight: '800' }}>{t(`battle-outcome-${outcome}`)}</Text>
      <Text style={{ color: LIGHT, textAlign: 'center' }}>{t(`battle-outcome-${outcome}-note`)}</Text>
      {battle.reward ? (
        <View style={{ alignItems: 'center', gap: space.s1 }}>
          <ChestArt kind={battle.reward.key} size={72} />
          <Text style={{ color: LIGHT }}>{t('battle-reward', { chest: t(chestTextKey(battle.reward.key)) })}</Text>
        </View>
      ) : null}
      <View style={{ flexDirection: 'row', gap: space.s2, alignSelf: 'stretch' }}>
        <View style={{ flex: 1 }}>
          <Button label={t('battle-back')} onPress={onLeave} />
        </View>
        {battle.reward ? (
          <View style={{ flex: 1 }}>
            <Button primary label={t('battle-open-chest')} onPress={() => onChest(battle.reward!.chest)} />
          </View>
        ) : null}
      </View>
    </View>
  );
}
