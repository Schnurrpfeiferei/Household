// Dungeons (#260): the list of dungeons, and one dungeon with its floors and
// the choice of a team. The server says what is open; this screen shows why
// something is not and starts a battle.

import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import {
  dungeonStoryKey,
  dungeonTextKey,
  eligible,
  floorOpen,
  lockTextKey,
  nextFloor,
  suggestTeam,
  toggleMember,
  type Battle,
  type Dungeon,
} from '../features/battle';
import { RARITY_COLOR, chestTextKey, creatureTextKey } from '../features/quests';
import { ChestArt, CreatureArt } from '../ui/CreatureArt';
import { ElementBadge } from '../ui/ElementIcon';
import { Button, Card, ErrorText, Icon, Text, colors, radius, space, styles } from '../ui/kit';
import { Chip, EmptyCard, ProgressBar } from '../ui/parts';

/** Loads the dungeons and the creatures once the screen opens. */
function useDungeons() {
  const hub = useHub();
  useEffect(() => {
    void hub.battles.load().then(() => hub.changed());
    void hub.rewards.loadCreatures().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  return hub;
}

export function DungeonsScreen({ onOpen, onBattle }: { onOpen: (key: string) => void; onBattle: (id: number) => void }) {
  const { t } = useTranslation();
  const hub = useDungeons();
  const { battles } = hub;
  if (!battles.loaded) return <EmptyCard icon="warn" title={t('quests-offline-title')} note={t('quests-offline-note')} />;
  return (
    <View style={{ gap: space.s3 }}>
      <Text style={styles.note}>{t('dungeons-intro')}</Text>
      {battles.open !== null ? <Button primary label={t('dungeons-continue')} onPress={() => onBattle(battles.open as number)} /> : null}
      {battles.dungeons.map((d) => (
        <DungeonCard key={d.key} dungeon={d} onPress={() => onOpen(d.key)} />
      ))}
    </View>
  );
}

function DungeonCard({ dungeon: d, onPress }: { dungeon: Dungeon; onPress: () => void }) {
  const { t } = useTranslation();
  const lock = lockTextKey(d.locked);
  const boss = d.floors[d.floors.length - 1]?.foes.find((f) => f.boss);
  const name = t(dungeonTextKey(d.key));
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${name}, ${t('dungeon-level', { level: d.min_level })}, ${t('dungeon-floors', { done: d.cleared, total: d.floors.length })}${lock ? `, ${t(lock, { level: d.min_level })}` : ''}`}
      onPress={onPress}
      style={({ pressed }) => [styles.sheet, { flexDirection: 'row', alignItems: 'center', gap: space.s3, opacity: lock ? 0.7 : 1, transform: [{ scale: pressed ? 0.98 : 1 }] }]}
    >
      <View style={{ width: 72, height: 72, borderRadius: radius.medium, backgroundColor: colors.sunken, alignItems: 'center', justifyContent: 'center' }}>
        {boss ? <CreatureArt species={boss.species} rarity="epic" size={64} silhouette={d.cleared < d.floors.length} /> : null}
        {lock ? (
          <View style={{ position: 'absolute', right: 4, bottom: 4 }}>
            <Icon name="warn" size={16} color={colors['ink-soft']} />
          </View>
        ) : null}
      </View>
      <View style={{ flex: 1, gap: space.s1 }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2 }}>
          <Text style={styles.label}>{name}</Text>
          {d.element ? <ElementBadge element={d.element} size={14} /> : null}
        </View>
        <Text style={styles.note}>{lock ? t(lock, { level: d.min_level }) : t('dungeon-level', { level: d.min_level })}</Text>
        <ProgressBar ratio={d.floors.length ? d.cleared / d.floors.length : 0} done={d.cleared >= d.floors.length} />
        <Text style={styles.note}>{t('dungeon-floors', { done: d.cleared, total: d.floors.length })}</Text>
      </View>
      <Icon name="chevron" size={18} color={colors['ink-soft']} />
    </Pressable>
  );
}

export function DungeonScreen({ dungeonKey, onBattle }: { dungeonKey: string; onBattle: (battle: Battle) => void }) {
  const { t } = useTranslation();
  const hub = useDungeons();
  const { battles, rewards } = hub;
  const d = battles.find(dungeonKey);
  const [floor, setFloor] = useState<number | null>(null);
  const [team, setTeam] = useState<string[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  if (!d) return <EmptyCard icon="dungeon" title={t(battles.loaded ? 'dungeon-unknown' : 'quests-offline-title')} note={t('quests-offline-note')} />;
  const lock = lockTextKey(d.locked);
  const shownFloor = floor ?? nextFloor(d);
  const allowed = eligible(rewards.creatures ?? [], d);
  const chosen = team ?? suggestTeam(rewards.creatures ?? [], d, battles.teamSize);
  const canStart = floorOpen(d, shownFloor) && chosen.length > 0 && !busy;

  const start = async () => {
    setBusy(true);
    setError(null);
    try {
      const battle = await battles.start(d.key, shownFloor, chosen);
      onBattle(battle);
    } catch (e) {
      setError(describe(e, t, 'battle-start-failed'));
    } finally {
      setBusy(false);
    }
  };

  return (
    <View style={{ gap: space.s4 }}>
      <Text style={styles.note}>{t(dungeonStoryKey(d.key))}</Text>
      {lock ? <EmptyCard title={t(lock, { level: d.min_level })} note={t('dungeon-locked-hint')} icon="warn" /> : null}

      <View style={{ gap: space.s2 }}>
        <Text style={styles.label}>{t('dungeon-floors-title')}</Text>
        {d.floors.map((f) => {
          const open = floorOpen(d, f.number);
          const selected = f.number === shownFloor;
          return (
            <Pressable
              key={f.number}
              accessibilityRole="button"
              accessibilityState={{ selected, disabled: !open }}
              accessibilityLabel={`${t('dungeon-floor', { number: f.number })}, ${f.foes.map((x) => `${t(creatureTextKey(x.species))} ${t('creature-level', { level: x.level })}`).join(', ')}`}
              disabled={!open}
              onPress={() => setFloor(f.number)}
              style={[styles.sheet, { flexDirection: 'row', alignItems: 'center', gap: space.s3, opacity: open ? 1 : 0.55, borderWidth: selected ? 2 : 0, borderColor: colors.ink }]}
            >
              <View style={{ width: 28, alignItems: 'center' }}>{f.cleared ? <Icon name="tick" size={20} color={colors.money} /> : <Text style={styles.label}>{f.number}</Text>}</View>
              <View style={{ flex: 1, flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
                {f.foes.map((x, i) => (
                  <View key={i} style={{ alignItems: 'center' }}>
                    <CreatureArt species={x.species} rarity={x.boss ? 'legendary' : 'common'} size={x.boss ? 56 : 44} />
                    <Text style={styles.note}>{x.boss ? t('dungeon-boss-level', { level: x.level }) : t('creature-level', { level: x.level })}</Text>
                  </View>
                ))}
              </View>
              <View style={{ alignItems: 'center' }}>
                <ChestArt kind={f.reward} size={36} />
                <Text style={styles.note}>{f.cleared ? t('dungeon-reward-taken') : t(chestTextKey(f.reward))}</Text>
              </View>
            </Pressable>
          );
        })}
      </View>

      <Card>
        <Text style={styles.label}>{t('dungeon-team', { chosen: chosen.length, size: battles.teamSize })}</Text>
        {allowed.length === 0 ? (
          <Text style={styles.note}>{t('dungeon-team-none', { level: d.min_level })}</Text>
        ) : (
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
            {allowed.map((c) => {
              const on = chosen.includes(c.species);
              return (
                <Pressable
                  key={c.species}
                  accessibilityRole="checkbox"
                  accessibilityState={{ checked: on }}
                  accessibilityLabel={`${t(creatureTextKey(c.species))}, ${t('creature-level', { level: c.level })}`}
                  onPress={() => setTeam(toggleMember(chosen, c.species, battles.teamSize))}
                  style={{ width: 88, alignItems: 'center', padding: space.s1, borderRadius: radius.medium, borderWidth: 2, borderColor: on ? RARITY_COLOR[c.rarity] : colors.line, backgroundColor: on ? colors.sunken : 'transparent' }}
                >
                  <CreatureArt species={c.species} rarity={c.rarity} size={56} />
                  <Text numberOfLines={1} style={styles.note}>{t(creatureTextKey(c.species))}</Text>
                  <Chip label={t('creature-level', { level: c.level })} tone={colors.ink} wash={on ? `${RARITY_COLOR[c.rarity]}55` : colors.sunken} />
                </Pressable>
              );
            })}
          </View>
        )}
        <Text style={styles.note}>{t('dungeon-team-hint')}</Text>
      </Card>

      {error ? <ErrorText>{error}</ErrorText> : null}
      <Button primary disabled={!canStart} label={t('dungeon-start', { number: shownFloor })} onPress={() => void start()} />
    </View>
  );
}
