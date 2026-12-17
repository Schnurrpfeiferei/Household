// Daily quests, the chests they earn and the collection of creatures. The
// server owns all of it; this screen reads and asks for a chest to be opened.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub } from '../data/hub';
import {
  ELEMENTS,
  RARITY_COLOR,
  chestTextKey,
  elementTextKey,
  filterByElement,
  creatureTextKey,
  groupChests,
  daysLeftInWeek,
  questDone,
  questRatio,
  questTextKey,
  sortCreatures,
  type Element,
  type Quest,
} from '../features/quests';
import { ChestArt, CreatureArt } from '../ui/CreatureArt';
import { QuestGiver } from '../ui/QuestGiver';
import { lastGreeted, questGiverOf, rememberGreeted, shouldGreet } from '../features/questGiver';
import { Button, Card, Choice, Text, colors, space, styles } from '../ui/kit';
import { ElementBadge } from '../ui/ElementIcon';
import { Chip, EmptyCard, ProgressBar } from '../ui/parts';
import { BoostDialog, BoostRow } from './BoostDialog';
import { CreatureDetail } from './CreatureDetail';
import { sortBoosts } from '../features/boosts';

export type RewardsTab = 'quests' | 'chests' | 'items' | 'creatures';
type Tab = RewardsTab;

/** One quest: what to do, how far, and the chest it gives. */
export function QuestRow({ quest }: { quest: Quest }) {
  const { t } = useTranslation();
  const done = questDone(quest);
  return (
    <View
      style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}
      accessible
      accessibilityLabel={`${t(questTextKey(quest.kind), { count: quest.goal })}. ${done ? t('quests-done') : t('quests-progress', { done: quest.progress, goal: quest.goal })}`}
    >
      <ChestArt kind={quest.chest} size={44} lid={done ? 0.6 : 0} />
      <View style={{ flex: 1, gap: space.s1 }}>
        <Text style={done ? [styles.label, { color: colors.money }] : styles.label}>{t(questTextKey(quest.kind), { count: quest.goal })}</Text>
        <ProgressBar ratio={questRatio(quest)} done={done} />
        <Text style={styles.note}>{done ? t('quests-done') : t('quests-progress', { done: quest.progress, goal: quest.goal })}</Text>
      </View>
    </View>
  );
}

/** This week's quests (#251), below the daily ones: harder, with a royal chest. */
function WeeklyQuests({ quests, left }: { quests: Quest[]; left: number }) {
  const { t } = useTranslation();
  return (
    <Card>
      <View style={{ flexDirection: 'row', alignItems: 'baseline', justifyContent: 'space-between', gap: space.s3 }}>
        <Text style={styles.label} accessibilityRole="header">
          {t('quests-weekly-title')}
        </Text>
        {left > 0 ? <Text style={styles.note}>{t('quests-weekly-left', { count: left })}</Text> : null}
      </View>
      {quests.map((q) => (
        <QuestRow key={q.id} quest={q} />
      ))}
      <Text style={styles.note}>{t('quests-weekly-note')}</Text>
    </Card>
  );
}

export function RewardsScreen({
  tab: fixed,
  onOpenChests,
  boostToUse,
}: {
  /** The part shown, chosen by the World screen's tabs (#182). */
  tab?: RewardsTab;
  /** Opens chests on their own screen (#232). */
  onOpenChests?: (ids: number[] | 'all') => void;
  /** A boost item to use at once, as after a chest gave one. */
  boostToUse?: string;
}) {
  const { t } = useTranslation();
  const hub = useHub();
  const { rewards } = hub;
  const [own, setTab] = useState<Tab>('quests');
  const tab = fixed ?? own;
  const [element, setElement] = useState<Element | null>(null);
  const [detail, setDetail] = useState<string | null>(null);
  // The boost item being used, from the list or from a chest that just gave one.
  const [boostUse, setBoostUse] = useState<string | null>(boostToUse ?? null);

  // A village character hands over the quests (#230); it tells its story with motion on the first visit of a server day.
  // Null until the first answer, so that the character does not show up before it is known whether it should hop in.
  const [greeting, setGreeting] = useState<boolean | null>(null);

  useEffect(() => {
    let live = true;
    void Promise.all([rewards.load(), lastGreeted(AsyncStorage)]).then(([, last]) => {
      hub.changed();
      if (!live) return;
      const greet = tab === 'quests' && rewards.loaded && shouldGreet(rewards.day, rewards.quests.length, last);
      setGreeting(greet);
      if (greet) void rememberGreeted(rewards.day, AsyncStorage);
    });
    void rewards.loadCreatures().then(() => hub.changed());
    void hub.avatar.load().then(() => hub.changed());
    void hub.boosts.load().then(() => hub.changed());
    return () => {
      live = false;
    };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const giver = rewards.day && greeting !== null ? questGiverOf(rewards.day) : null;
  const quests = (
    <View style={{ gap: space.s3 }}>
      {greeting === null && rewards.quests.length > 0 ? null : giver && rewards.quests.length > 0 ? (
        <QuestGiver
          giver={giver.giver}
          nameKey={giver.nameKey}
          storyKey={giver.storyKey}
          quests={rewards.quests.map((q) => <QuestRow key={q.id} quest={q} />)}
          animate={!!greeting}
        />
      ) : rewards.quests.length === 0 ? (
        <EmptyCard icon="star" title={t(rewards.loaded ? 'quests-empty-title' : 'quests-offline-title')} note={t(rewards.loaded ? 'quests-empty-note' : 'quests-offline-note')} />
      ) : (
        <Card>
          <Text style={styles.label}>{t('quests-title')}</Text>
          {rewards.quests.map((q) => (
            <QuestRow key={q.id} quest={q} />
          ))}
          <Text style={styles.note}>{t('quests-reset')}</Text>
        </Card>
      )}
      {rewards.weekly.length > 0 ? <WeeklyQuests quests={rewards.weekly} left={daysLeftInWeek(rewards.day, rewards.weekEnds)} /> : null}
    </View>
  );

  const groups = groupChests(rewards.chests);
  const chests =
    groups.length === 0 ? (
      <EmptyCard icon="chest" title={t('chests-empty-title')} note={t('chests-empty-note')} />
    ) : (
      <View style={{ gap: space.s3 }}>
        <Button primary label={t('chests-open-all', { count: rewards.chests.length })} onPress={() => onOpenChests?.('all')} />
        {groups.map((g) => (
          <Card key={g.key}>
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
              <ChestArt kind={g.key} size={64} />
              <View style={{ flex: 1 }}>
                <Text style={styles.label}>{t(chestTextKey(g.key))}</Text>
                <Text style={styles.note}>{t('chests-count', { count: g.ids.length })}</Text>
              </View>
              <Button small label={t('chests-open')} a11y={t('chests-open-a11y', { name: t(chestTextKey(g.key)) })} onPress={() => onOpenChests?.([g.ids[0]])} />
            </View>
          </Card>
        ))}
      </View>
    );

  const boosts = sortBoosts(hub.boosts.items);
  const items =
    boosts.length === 0 ? (
      <EmptyCard icon="bag" title={t('boosts-empty-title')} note={t(hub.boosts.loaded ? 'boosts-empty-note' : 'quests-offline-note')} />
    ) : (
      <View style={{ gap: space.s3 }}>
        <Text style={styles.note}>{t('boosts-hint')}</Text>
        {boosts.map((i) => (
          <BoostRow key={i.key} item={i} onPress={() => setBoostUse(i.key)} />
        ))}
      </View>
    );

  const all = sortCreatures(rewards.creatures ?? []);
  const list = filterByElement(all, element);
  const found = all.filter((c) => c.count > 0).length;
  const shown = detail ? all.find((c) => c.species === detail) : undefined;
  const creatures = (
    <View style={{ gap: space.s3 }}>
      <Text style={styles.note}>{t('creatures-found', { found, total: all.length })}</Text>
      <Choice
        label={t('creatures-filter')}
        value={element ?? 'all'}
        options={[
          { value: 'all' as const, label: t('creatures-filter-all') },
          ...ELEMENTS.map((e) => ({ value: e, label: t(elementTextKey(e)) })),
        ]}
        onChange={(value) => setElement(value === 'all' ? null : value)}
      />
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s3 }}>
        {list.map((c) => {
          const seen = c.count > 0;
          const label = seen ? t(creatureTextKey(c.species)) : t('creature-hidden');
          return (
            <Pressable
              key={c.species}
              accessibilityRole={seen ? 'button' : undefined}
              accessibilityLabel={
                seen
                  ? t('creature-a11y-card', { name: label, rarity: t(`rarity-${c.rarity}`), element: t(elementTextKey(c.element)), level: c.level, count: c.count })
                  : `${label}, ${t(`rarity-${c.rarity}`)}, ${t(elementTextKey(c.element))}`
              }
              disabled={!seen}
              onPress={() => setDetail(c.species)}
              style={[styles.sheet, { flexBasis: '47%', flexGrow: 1, alignItems: 'center', gap: space.s1, borderTopWidth: 3, borderTopColor: seen ? RARITY_COLOR[c.rarity] : colors.line }]}
            >
              <CreatureArt species={c.species} rarity={c.rarity} size={96} silhouette={!seen} />
              <Text style={[styles.label, { textAlign: 'center' }]}>{label}</Text>
              <Chip label={t(`rarity-${c.rarity}`)} tone={seen ? '#1d1b18' : colors['ink-soft']} wash={seen ? `${RARITY_COLOR[c.rarity]}55` : colors.sunken} />
              <ElementBadge element={c.element} size={16} />
              {seen ? (
                <Text style={styles.note}>
                  {t('creature-level', { level: c.level })}
                  {c.companion ? ` · ${t('companion-badge')}` : ''} · {t('creature-count', { count: c.count })}
                </Text>
              ) : null}
            </Pressable>
          );
        })}
      </View>
      {rewards.creatures !== null && list.length === 0 ? <EmptyCard icon="paw" title={t('creatures-filter-empty')} note={t('creatures-filter-empty-note')} /> : null}
      {rewards.creatures === null ? <EmptyCard icon="warn" title={t('quests-offline-title')} note={t('quests-offline-note')} /> : null}
    </View>
  );

  return (
    <View style={{ gap: space.s4 }}>
      {fixed ? null : <Choice
        label={t('rewards-view')}
        value={tab}
        options={[
          { value: 'quests' as const, label: t('rewards-tab-quests') },
          { value: 'chests' as const, label: `${t('rewards-tab-chests')}${rewards.chests.length ? ` (${rewards.chests.length})` : ''}` },
          { value: 'items' as const, label: t('rewards-tab-items') },
          { value: 'creatures' as const, label: t('rewards-tab-creatures') },
        ]}
        onChange={setTab}
      />}
      {tab === 'quests' ? quests : tab === 'chests' ? chests : tab === 'items' ? items : creatures}
      {boostUse !== null ? <BoostDialog item={boostUse} onClose={() => setBoostUse(null)} /> : null}
      {shown ? <CreatureDetail creature={shown} onClose={() => setDetail(null)} /> : null}
    </View>
  );
}
