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
  questDone,
  questRatio,
  questTextKey,
  sortCreatures,
  type Element,
  type Quest,
} from '../features/quests';
import { ChestArt, CreatureArt } from '../ui/CreatureArt';
import { ChestOpening } from '../ui/ChestOpening';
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

export function RewardsScreen({ openAll = 0, tab: fixed }: { /** Raised to open every waiting chest, as from the world. */ openAll?: number; /** The part shown, chosen by the World screen's tabs (#182). */ tab?: RewardsTab }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { rewards } = hub;
  const [own, setTab] = useState<Tab>('quests');
  const tab = fixed ?? own;
  // The chests being opened one after the other, and the one in the animation.
  const [queue, setQueue] = useState<number[] | null>(null);
  const [element, setElement] = useState<Element | null>(null);
  const [detail, setDetail] = useState<string | null>(null);
  // The boost item being used, from the list or from a chest that just gave one.
  const [boostUse, setBoostUse] = useState<string | null>(null);

  // The day whose quests a village character hands over (#230): the first visit of each server day.
  const [greeting, setGreeting] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    void Promise.all([rewards.load(), lastGreeted(AsyncStorage)]).then(([, last]) => {
      hub.changed();
      if (!live || tab !== 'quests' || !rewards.loaded || !shouldGreet(rewards.day, rewards.quests.length, last)) return;
      setGreeting(rewards.day);
      // The visit counts, whether or not the quests are accepted.
      void rememberGreeted(rewards.day, AsyncStorage);
    });
    void rewards.loadCreatures().then(() => hub.changed());
    void hub.avatar.load().then(() => hub.changed());
    void hub.boosts.load().then(() => hub.changed());
    return () => {
      live = false;
    };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (openAll > 0 && rewards.chests.length) setQueue(rewards.chests.map((c) => c.id));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [openAll]);

  const current = queue?.[0] ?? null;
  const chest = rewards.chests.find((c) => c.id === current);
  const finish = () => {
    setQueue(null);
    void rewards.load().then(() => hub.changed());
    void hub.boosts.load().then(() => hub.changed());
  };

  const giver = greeting ? questGiverOf(greeting) : null;
  const quests = (
    <View style={{ gap: space.s3 }}>
      {giver && rewards.quests.length > 0 ? (
        <QuestGiver
          giver={giver.giver}
          nameKey={giver.nameKey}
          storyKey={giver.storyKey}
          quests={rewards.quests.map((q) => <QuestRow key={q.id} quest={q} />)}
          onAccept={() => setGreeting(null)}
        />
      ) : rewards.quests.length === 0 ? (
        <EmptyCard title={t(rewards.loaded ? 'quests-empty-title' : 'quests-offline-title')} note={t(rewards.loaded ? 'quests-empty-note' : 'quests-offline-note')} />
      ) : (
        <Card>
          <Text style={styles.label}>{t('quests-title')}</Text>
          {rewards.quests.map((q) => (
            <QuestRow key={q.id} quest={q} />
          ))}
          <Text style={styles.note}>{t('quests-reset')}</Text>
        </Card>
      )}
    </View>
  );

  const groups = groupChests(rewards.chests);
  const chests =
    groups.length === 0 ? (
      <EmptyCard title={t('chests-empty-title')} note={t('chests-empty-note')} />
    ) : (
      <View style={{ gap: space.s3 }}>
        <Button primary label={t('chests-open-all', { count: rewards.chests.length })} onPress={() => setQueue(rewards.chests.map((c) => c.id))} />
        {groups.map((g) => (
          <Card key={g.key}>
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
              <ChestArt kind={g.key} size={64} />
              <View style={{ flex: 1 }}>
                <Text style={styles.label}>{t(chestTextKey(g.key))}</Text>
                <Text style={styles.note}>{t('chests-count', { count: g.ids.length })}</Text>
              </View>
              <Button small label={t('chests-open')} a11y={t('chests-open-a11y', { name: t(chestTextKey(g.key)) })} onPress={() => setQueue([g.ids[0]])} />
            </View>
          </Card>
        ))}
      </View>
    );

  const boosts = sortBoosts(hub.boosts.items);
  const items =
    boosts.length === 0 ? (
      <EmptyCard title={t('boosts-empty-title')} note={t(hub.boosts.loaded ? 'boosts-empty-note' : 'quests-offline-note')} />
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
      {rewards.creatures !== null && list.length === 0 ? <EmptyCard title={t('creatures-filter-empty')} note={t('creatures-filter-empty-note')} /> : null}
      {rewards.creatures === null ? <EmptyCard title={t('quests-offline-title')} note={t('quests-offline-note')} /> : null}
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
      {current !== null && chest ? (
        <ChestOpening
          key={current}
          chestKey={chest.key}
          open={() => rewards.open(current)}
          waiting={(queue?.length ?? 1) - 1}
          onClose={finish}
          onNext={() => setQueue((q) => (q && q.length > 1 ? q.slice(1) : null))}
          onUse={(item) => {
            finish();
            setBoostUse(item);
          }}
          look={hub.avatar.data?.look}
          worn={hub.avatar.data?.worn}
          onWear={async (slot, item) => {
            await hub.avatar.wear(slot, item);
            hub.changed();
          }}
        />
      ) : null}
    </View>
  );
}
