// Online play through a Hub (#287): opting in, the arena, boards, the league,
// the season, friends and their houses, events, the ghost raid and shared
// recipes. One route with a page; every page asks the server, which asks the
// Hub, so nothing here works offline. Without a Hub the area says so and
// offers nothing else.

import { randomUUID } from 'expo-crypto';
import { useCallback, useEffect, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { ApiError } from '../api/client';
import { useHub } from '../data/hub';
import {
  BOARDS,
  boardVerified,
  claimableTiers,
  duelsLeft,
  eventClaimable,
  eventRunning,
  friendCode,
  inboxCount,
  nextTier,
  onlineErrorKey,
  publicName,
  raidClaimable,
  raidHittable,
  ratio,
  thingTextKey,
  tradeStep,
  type Board,
  type Duel,
  type Friend,
  type Reward,
  type Scope,
  type Trade,
  type TradeItem,
} from '../features/online';
import { WORLD_ITEMS } from '../features/pocket';
import { creatureTextKey } from '../features/quests';
import { CreatureArt } from '../ui/CreatureArt';
import { ListRow, SummaryCard } from '../ui/design';
import { Button, Card, Choice, ErrorText, Field, Heading, Text, colors, space, styles } from '../ui/kit';
import { Confirm, EmptyCard, ProgressBar } from '../ui/parts';

export type OnlinePage = 'main' | 'arena' | 'boards' | 'league' | 'season' | 'friends' | 'visit' | 'events' | 'raid' | 'recipes' | 'recipe';

const TITLES: Record<OnlinePage, string> = {
  main: 'screen-online',
  arena: 'online-arena',
  boards: 'online-boards',
  league: 'online-league',
  season: 'online-season',
  friends: 'online-friends',
  visit: 'online-visit',
  events: 'online-events',
  raid: 'online-raid',
  recipes: 'online-recipes',
  recipe: 'online-recipes',
};

export const onlinePageTitle = (page: OnlinePage) => TITLES[page] ?? 'screen-online';

type Go = (page: OnlinePage, id?: number) => void;

const today = () => new Date().toISOString().slice(0, 10);

/** Loads something from the server once, and again on `reload`. */
function useLoad<T>(load: () => Promise<T>): { data: T | null; error: string | null; reload: () => void; set: (value: T) => void } {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [seq, setSeq] = useState(0);
  useEffect(() => {
    let live = true;
    load().then(
      (value) => live && (setData(value), setError(null)),
      (e: unknown) => live && setError(codeOf(e)),
    );
    return () => {
      live = false;
    };
  }, [seq]); // eslint-disable-line react-hooks/exhaustive-deps
  return { data, error, reload: useCallback(() => setSeq((n) => n + 1), []), set: setData };
}

const codeOf = (e: unknown) => (e instanceof ApiError ? (e.status === 0 ? 'hub_unavailable' : e.code) : 'unknown');

/** Runs an action and keeps its error, as a text key, for the screen. */
function useAction(): [string | null, (run: () => Promise<unknown>) => Promise<boolean>] {
  const [error, setError] = useState<string | null>(null);
  const act = useCallback(async (run: () => Promise<unknown>) => {
    try {
      await run();
      setError(null);
      return true;
    } catch (e) {
      setError(onlineErrorKey(codeOf(e)));
      return false;
    }
  }, []);
  return [error, act];
}

function Failed({ code }: { code: string }) {
  const { t } = useTranslation();
  return <EmptyCard title={t('online-error-title')} note={t(onlineErrorKey(code))} icon="warn" />;
}

function RewardText({ reward }: { reward: Reward }) {
  const { t } = useTranslation();
  return <Text style={styles.meta}>{t('online-reward', { reward: t(thingTextKey(reward.kind, reward.key)) })}</Text>;
}

export function OnlineScreen({ page, id, onPage, onRecipe }: { page: OnlinePage; id: number; onPage: Go; onRecipe: (row: string) => void }) {
  switch (page) {
    case 'arena':
      return <ArenaPage />;
    case 'boards':
      return <BoardsPage />;
    case 'league':
      return <LeaguePage />;
    case 'season':
      return <SeasonPage />;
    case 'friends':
      return <FriendsPage onVisit={(friend) => onPage('visit', friend)} />;
    case 'visit':
      return <VisitPage friend={id} />;
    case 'events':
      return <EventsPage />;
    case 'raid':
      return <RaidPage onBoard={() => onPage('boards')} />;
    case 'recipes':
      return <RecipesPage onOpen={(recipe) => onPage('recipe', recipe)} />;
    case 'recipe':
      return <SharedRecipePage recipe={id} onCopied={onRecipe} />;
    default:
      return <MainPage onPage={onPage} />;
  }
}

// ---- Opting in ----

function MainPage({ onPage }: { onPage: Go }) {
  const { t } = useTranslation();
  const hub = useHub();
  const state = useLoad(() => hub.online.load());
  const [leaving, setLeaving] = useState(false);
  const [error, act] = useAction();
  if (state.error) return <Failed code={state.error} />;
  const online = state.data;
  if (!online) return <Text style={styles.note}>{t('online-loading')}</Text>;
  if (!online.available) return <EmptyCard title={t('online-unavailable-title')} note={t('online-unavailable-note')} icon="world" />;
  if (!online.opted_in) return <JoinForm onJoined={state.set} />;

  const places: { page: OnlinePage; icon: 'star' | 'paw' | 'chest' | 'household' | 'calendar' | 'dungeon' | 'recipes' | 'filter' | 'home'; note: string }[] = [
    { page: 'arena', icon: 'paw', note: 'online-arena-note' },
    { page: 'raid', icon: 'dungeon', note: 'online-raid-note' },
    { page: 'boards', icon: 'star', note: 'online-boards-note' },
    { page: 'league', icon: 'household', note: 'online-league-note' },
    { page: 'season', icon: 'chest', note: 'online-season-note' },
    { page: 'friends', icon: 'home', note: 'online-friends-note' },
    { page: 'events', icon: 'calendar', note: 'online-events-note' },
    { page: 'recipes', icon: 'recipes', note: 'online-recipes-note' },
  ];
  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <Text style={styles.label}>{t('online-you', { name: online.public_name ?? '' })}</Text>
        <Text style={styles.note}>{t('online-friend-code', { code: online.friend_code ?? '' })}</Text>
        <Text style={styles.meta}>{t(online.share_stats ? 'online-sharing-stats' : 'online-not-sharing-stats')}</Text>
      </Card>
      {places.map((p) => (
        <SummaryCard key={p.page} icon={p.icon} tone="world" title={t(TITLES[p.page])} lines={[t(p.note)]} onPress={() => onPage(p.page)} />
      ))}
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      <Button outline label={t('online-leave')} onPress={() => setLeaving(true)} />
      <Confirm
        visible={leaving}
        title={t('online-leave')}
        note={t('online-leave-note')}
        confirm={t('online-leave')}
        cancel={t('online-cancel')}
        onClose={() => setLeaving(false)}
        onConfirm={() => {
          setLeaving(false);
          void act(async () => state.set(await hub.online.leave()));
        }}
      />
    </View>
  );
}

function JoinForm({ onJoined }: { onJoined: (state: Awaited<ReturnType<ReturnType<typeof useHub>['online']['load']>>) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [name, setName] = useState('');
  const [share, setShare] = useState<'yes' | 'no'>('no');
  const [error, act] = useAction();
  const valid = publicName(name);
  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <Heading small>{t('online-join-title')}</Heading>
        <Text style={styles.note}>{t('online-join-intro')}</Text>
        <Text style={styles.note}>{t('online-join-shared')}</Text>
        <Text style={styles.note}>{t('online-join-not-shared')}</Text>
      </Card>
      <Field label={t('online-public-name')} hint={t('online-public-name-hint')} value={name} onChangeText={setName} maxLength={40} />
      <Choice
        label={t('online-share-stats')}
        value={share}
        options={[
          { value: 'no', label: t('online-share-no') },
          { value: 'yes', label: t('online-share-yes') },
        ]}
        onChange={setShare}
      />
      <Text style={styles.meta}>{t('online-share-stats-note')}</Text>
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      <Button primary disabled={!valid} label={t('online-join')} onPress={() => valid && void act(async () => onJoined(await hub.online.join(valid, share === 'yes')))} />
    </View>
  );
}

// ---- Arena ----

function ArenaPage() {
  const { t } = useTranslation();
  const hub = useHub();
  const arena = useLoad(() => hub.online.arena());
  const [team, setTeam] = useState<string[] | null>(null);
  const [duel, setDuel] = useState<Duel | null>(null);
  const [error, act] = useAction();
  useEffect(() => {
    void hub.rewards.loadCreatures().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  if (arena.error) return <Failed code={arena.error} />;
  const a = arena.data;
  if (!a) return <Text style={styles.note}>{t('online-loading')}</Text>;
  const chosen = team ?? a.team.map((c) => c.species);
  const owned = (hub.rewards.creatures ?? []).filter((c) => c.count > 0);
  const size = hub.battles.teamSize || 3;
  const toggle = (species: string) =>
    setTeam(chosen.includes(species) ? chosen.filter((s) => s !== species) : chosen.length < size ? [...chosen, species] : chosen);
  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <Text style={styles.subheading}>{t('online-rating', { rating: a.rating })}</Text>
        <Text style={styles.note}>{t('online-record', { wins: a.wins, losses: a.losses, draws: a.draws })}</Text>
        <Text style={styles.meta}>{t('online-duels-left', { count: duelsLeft(a) })}</Text>
        {!a.ranked ? <Text style={styles.meta}>{t('online-not-ranked')}</Text> : null}
      </Card>
      <Heading small>{t('online-team')}</Heading>
      <Text style={styles.note}>{t('online-team-note', { count: size })}</Text>
      {owned.length === 0 ? <Text style={styles.note}>{t('online-team-empty')}</Text> : null}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
        {owned.map((c) => (
          <Button key={c.species} small primary={chosen.includes(c.species)} outline={!chosen.includes(c.species)} label={t('online-creature-level', { name: t(creatureTextKey(c.species)), level: c.level })} onPress={() => toggle(c.species)} />
        ))}
      </View>
      <Button outline disabled={chosen.length === 0} label={t('online-team-save')} onPress={() => void act(async () => arena.set(await hub.online.setTeam(chosen)))} />
      <Button
        primary
        disabled={a.team.length === 0 || duelsLeft(a) === 0}
        label={t('online-fight')}
        onPress={() =>
          void act(async () => {
            setDuel(await hub.online.fight());
            arena.reload();
          })
        }
      />
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      {duel ? (
        <Card>
          <Text style={styles.label}>{t(`online-outcome-${duel.summary.outcome}`)}</Text>
          <Text style={styles.note}>{t('online-duel-against', { name: duel.summary.opponent, instance: duel.summary.opponent_instance })}</Text>
          <Text style={styles.meta}>{t('online-rating-change', { change: signed(duel.summary.rating_change) })}</Text>
          <View style={{ flexDirection: 'row', gap: space.s2 }}>
            {duel.foe.map((f, i) => (
              <CreatureArt key={i} species={f.species} rarity="rare" size={56} />
            ))}
          </View>
        </Card>
      ) : null}
      {a.recent.length > 0 ? <Heading small>{t('online-recent')}</Heading> : null}
      {a.recent.map((d) => (
        <View key={d.id} style={{ gap: 2 }}>
          <Text style={styles.label}>
            {t(`online-outcome-${d.outcome}`)} · {d.opponent}
          </Text>
          <Text style={styles.meta}>
            {t(d.attacked ? 'online-duel-attacked' : 'online-duel-defended')} · {t('online-rating-change', { change: signed(d.rating_change) })}
          </Text>
        </View>
      ))}
    </View>
  );
}

const signed = (n: number) => (n > 0 ? `+${n}` : String(n));

// ---- Boards ----

function BoardsPage() {
  const { t } = useTranslation();
  const hub = useHub();
  const [board, setBoard] = useState<Board>('pvp');
  const [scope, setScope] = useState<Scope>('global');
  const [seq, setSeq] = useState(0);
  const data = useLoad(() => hub.online.leaderboard(board, scope));
  useEffect(() => {
    if (seq > 0) data.reload();
  }, [seq]); // eslint-disable-line react-hooks/exhaustive-deps
  const pick = (next: () => void) => {
    next();
    setSeq((n) => n + 1);
  };
  const shown = data.data && data.data.board === board && data.data.scope === scope ? data.data : null;
  return (
    <View style={{ gap: space.s4 }}>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
        {BOARDS.map((b) => (
          <Button key={b} small primary={b === board} outline={b !== board} label={t(`online-board-${b}`)} onPress={() => pick(() => setBoard(b))} />
        ))}
      </View>
      <Choice
        value={scope}
        options={[
          { value: 'global', label: t('online-scope-global') },
          { value: 'instance', label: t('online-scope-instance') },
        ]}
        onChange={(s) => pick(() => setScope(s))}
      />
      <Text style={[styles.meta, !boardVerified(board) && { color: colors.danger }]}>{t(boardVerified(board) ? 'online-board-verified' : 'online-board-unverified')}</Text>
      {data.error ? <Failed code={data.error} /> : null}
      {shown && shown.top.length === 0 ? <Text style={styles.note}>{t('online-board-empty')}</Text> : null}
      {shown?.top.map((e) => (
        <View key={`${e.rank}-${e.name}-${e.instance}`} style={{ flexDirection: 'row', gap: space.s3, alignItems: 'center' }}>
          <Text style={[styles.label, { width: 40 }]}>{e.rank}</Text>
          <View style={{ flex: 1 }}>
            <Text style={[styles.label, e.you && { color: colors.world }]}>{e.you ? t('online-board-you', { name: e.name }) : e.name}</Text>
            <Text style={styles.meta}>{e.instance}</Text>
          </View>
          <Text style={styles.label}>{e.value}</Text>
        </View>
      ))}
      {shown?.you && !shown.top.some((e) => e.you) ? <Text style={styles.note}>{t('online-board-your-place', { rank: shown.you.rank, value: shown.you.value })}</Text> : null}
    </View>
  );
}

// ---- League and season ----

function LeaguePage() {
  const { t } = useTranslation();
  const hub = useHub();
  const league = useLoad(() => hub.online.league());
  if (league.error) return <Failed code={league.error} />;
  const l = league.data;
  if (!l) return <Text style={styles.note}>{t('online-loading')}</Text>;
  if (l.division === null) return <EmptyCard icon="star" title={t('online-league-none-title')} note={t('online-league-none-note')} />;
  return (
    <View style={{ gap: space.s3 }}>
      <Text style={styles.subheading}>{t('online-division', { division: l.division, divisions: l.divisions })}</Text>
      <Text style={styles.meta}>{t('online-league-rules')}</Text>
      {l.group.map((r) => (
        <View key={`${r.rank}-${r.name}`} style={{ flexDirection: 'row', gap: space.s3 }}>
          <Text style={[styles.label, { width: 32 }]}>{r.rank}</Text>
          <Text style={[styles.label, { flex: 1 }, r.you && { color: colors.world }]}>{r.name}</Text>
          <Text style={styles.label}>{t('online-points', { count: r.points })}</Text>
        </View>
      ))}
      {l.last ? (
        <Text style={styles.note}>
          {t(l.last.moved > 0 ? 'online-league-last-up' : l.last.moved < 0 ? 'online-league-last-down' : 'online-league-last-stayed', { rank: l.last.rank })}
        </Text>
      ) : null}
    </View>
  );
}

function SeasonPage() {
  const { t } = useTranslation();
  const hub = useHub();
  const season = useLoad(() => hub.online.season());
  const [error, act] = useAction();
  if (season.error) return <Failed code={season.error} />;
  const s = season.data;
  if (!s) return <Text style={styles.note}>{t('online-loading')}</Text>;
  const next = nextTier(s);
  const open = claimableTiers(s);
  return (
    <View style={{ gap: space.s3 }}>
      <Card>
        <Text style={styles.subheading}>{t('online-points', { count: s.points })}</Text>
        <Text style={styles.meta}>{t('online-season-ends', { day: s.ends_on })}</Text>
        {next ? <ProgressBar ratio={ratio(s.points, next.points)} done={false} /> : null}
        {next ? <Text style={styles.meta}>{t('online-season-next', { count: next.points - s.points })}</Text> : null}
      </Card>
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      {s.tiers.map((tier) => (
        <View key={tier.tier} style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
          <View style={{ flex: 1 }}>
            <Text style={styles.label}>{t('online-tier', { tier: tier.tier, points: tier.points })}</Text>
            <RewardText reward={tier.reward} />
          </View>
          {tier.claimed ? (
            <Text style={styles.meta}>{t('online-claimed')}</Text>
          ) : open.includes(tier) ? (
            <Button small primary label={t('online-claim')} onPress={() => void act(async () => (await hub.online.claimTier(tier.tier), season.reload()))} />
          ) : null}
        </View>
      ))}
    </View>
  );
}

// ---- Friends ----

function FriendsPage({ onVisit }: { onVisit: (friend: number) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const friends = useLoad(() => hub.online.friends());
  const inbox = useLoad(() => hub.online.inbox());
  const [code, setCode] = useState('');
  const [error, act] = useAction();
  if (friends.error) return <Failed code={friends.error} />;
  const f = friends.data;
  if (!f) return <Text style={styles.note}>{t('online-loading')}</Text>;
  const row = (friend: Friend, extra: ReactNode) => (
    <View key={friend.id} style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2 }}>
      <View style={{ flex: 1 }}>
        <Text style={styles.label}>{friend.name}</Text>
        <Text style={styles.meta}>{friend.instance}</Text>
      </View>
      {extra}
    </View>
  );
  const afterTrade = () => {
    inbox.reload();
    void hub.pocket.load().then(() => hub.changed());
  };
  return (
    <View style={{ gap: space.s4 }}>
      <Text style={styles.note}>{t('online-friend-code', { code: hub.online.state?.friend_code ?? '' })}</Text>
      <Field label={t('online-friend-add')} hint={t('online-friend-add-hint')} value={code} onChangeText={setCode} autoCapitalize="characters" />
      <Button
        outline
        disabled={friendCode(code).length === 0}
        label={t('online-friend-ask')}
        onPress={() =>
          void act(async () => {
            friends.set(await hub.online.addFriend(code));
            setCode('');
          })
        }
      />
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      {f.incoming.length > 0 ? <Heading small>{t('online-friends-incoming')}</Heading> : null}
      {f.incoming.map((x) =>
        row(
          x,
          <>
            <Button small primary label={t('online-accept')} onPress={() => void act(async () => friends.set(await hub.online.acceptFriend(x.id)))} />
            <Button small outline label={t('online-decline')} onPress={() => void act(async () => friends.set(await hub.online.removeFriend(x.id)))} />
          </>,
        ),
      )}
      <Heading small>{t('online-friends')}</Heading>
      {f.friends.length === 0 ? <Text style={styles.note}>{t('online-friends-empty')}</Text> : null}
      {f.friends.map((x) => (
        <ListRow key={x.id} icon="home" title={x.name} meta={x.instance} onPress={() => onVisit(x.id)} />
      ))}
      {f.outgoing.length > 0 ? <Heading small>{t('online-friends-outgoing')}</Heading> : null}
      {f.outgoing.map((x) => row(x, <Button small outline label={t('online-cancel')} onPress={() => void act(async () => friends.set(await hub.online.removeFriend(x.id)))} />))}

      <Heading small>{t('online-inbox', { count: inbox.data ? inboxCount(inbox.data) : 0 })}</Heading>
      {inbox.data && inbox.data.gifts.length === 0 && inbox.data.trades.length === 0 ? <Text style={styles.note}>{t('online-inbox-empty')}</Text> : null}
      {inbox.data?.gifts.map((g) =>
        row(
          { ...g.from, name: t('online-gift-from', { name: g.from.name, thing: t(thingTextKey('item', g.item)), count: g.count }) },
          <Button small primary label={t('online-take')} onPress={() => void act(async () => (await hub.online.claimGift(g.id), afterTrade()))} />,
        ),
      )}
      {inbox.data?.trades.map((trade) => <TradeRow key={trade.id} trade={trade} onDone={afterTrade} act={act} />)}
    </View>
  );
}

function TradeRow({ trade, onDone, act }: { trade: Trade; onDone: () => void; act: (run: () => Promise<unknown>) => Promise<boolean> }) {
  const { t } = useTranslation();
  const hub = useHub();
  const thing = (i: TradeItem) => t('online-thing-count', { thing: t(thingTextKey(i.kind, i.key)), count: i.count });
  const step = tradeStep(trade);
  const run = (fn: () => Promise<unknown>) => void act(async () => (await fn(), onDone()));
  return (
    <View style={{ gap: space.s1 }}>
      <Text style={styles.label}>{t(trade.mine ? 'online-trade-mine' : 'online-trade-theirs', { name: trade.other.name, give: thing(trade.give), want: thing(trade.want) })}</Text>
      <Text style={styles.meta}>{t(`online-trade-${trade.status}`)}</Text>
      <View style={{ flexDirection: 'row', gap: space.s2 }}>
        {step === 'answer' ? (
          <>
            <Button small primary label={t('online-accept')} onPress={() => run(() => hub.online.actTrade(trade.id, 'accept'))} />
            <Button small outline label={t('online-decline')} onPress={() => run(() => hub.online.actTrade(trade.id, 'decline'))} />
          </>
        ) : null}
        {step === 'cancel' ? <Button small outline label={t('online-cancel')} onPress={() => run(() => hub.online.actTrade(trade.id, 'cancel'))} /> : null}
        {step === 'claim' ? <Button small primary label={t('online-take')} onPress={() => run(() => hub.online.claimTrade(trade.id))} /> : null}
      </View>
    </View>
  );
}

const ALL_ITEMS = Object.values(WORLD_ITEMS).flat();

function VisitPage({ friend }: { friend: number }) {
  const { t } = useTranslation();
  const hub = useHub();
  const visit = useLoad(() => hub.online.visit(friend));
  const [item, setItem] = useState<string | null>(null);
  const [want, setWant] = useState<string>(ALL_ITEMS[0]);
  const [count, setCount] = useState('1');
  const [wantCount, setWantCount] = useState('1');
  const [done, setDone] = useState<string | null>(null);
  const [error, act] = useAction();
  useEffect(() => {
    void hub.pocket.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  if (visit.error) return <Failed code={visit.error} />;
  const v = visit.data;
  if (!v) return <Text style={styles.note}>{t('online-loading')}</Text>;
  const pocket = (hub.pocket.data?.items ?? []).filter((i) => i.count > 0);
  const amount = Math.max(1, Math.min(20, Number(count) || 1));
  const wantAmount = Math.max(1, Math.min(20, Number(wantCount) || 1));
  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <Text style={styles.subheading}>{v.friend.name}</Text>
        <Text style={styles.meta}>{v.friend.instance}</Text>
        <Text style={styles.note}>{t('online-likes', { count: v.likes })}</Text>
        <Button small primary={!v.liked_today} outline={v.liked_today} disabled={v.liked_today} label={t(v.liked_today ? 'online-liked' : 'online-like')} onPress={() => void act(async () => visit.set(await hub.online.like(friend)))} />
      </Card>
      <Heading small>{t('online-their-house')}</Heading>
      {v.house ? (
        <Text style={styles.note}>
          {t('online-house-summary', { count: v.house.pieces.length })} {v.house.pieces.map((p) => t(`house-piece-${p.piece}`)).join(', ')}
        </Text>
      ) : (
        <Text style={styles.note}>{t('online-house-none')}</Text>
      )}
      <Heading small>{t('online-their-creatures')}</Heading>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s3 }}>
        {v.creatures.map((c) => (
          <View key={c.species} style={{ alignItems: 'center', width: 80 }}>
            <CreatureArt species={c.species} rarity="rare" size={64} />
            <Text style={styles.meta}>{t('online-creature-level', { name: t(creatureTextKey(c.species)), level: c.level })}</Text>
          </View>
        ))}
      </View>
      <Heading small>{t('online-gift')}</Heading>
      {pocket.length === 0 ? <Text style={styles.note}>{t('online-pocket-empty')}</Text> : null}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
        {pocket.map((p) => (
          <Button key={p.item} small primary={item === p.item} outline={item !== p.item} label={t('online-thing-count', { thing: t(thingTextKey('item', p.item)), count: p.count })} onPress={() => setItem(p.item)} />
        ))}
      </View>
      <Field label={t('online-count')} value={count} onChangeText={setCount} keyboardType="number-pad" />
      <Button
        outline
        disabled={!item}
        label={t('online-gift-send')}
        onPress={() =>
          item &&
          void act(async () => {
            await hub.online.gift(friend, item, amount);
            await hub.pocket.load();
            hub.changed();
            setDone('online-gift-sent');
          })
        }
      />
      <Heading small>{t('online-trade')}</Heading>
      <Text style={styles.note}>{t('online-trade-note')}</Text>
      <Text style={styles.label}>{t('online-trade-want')}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
        {ALL_ITEMS.map((key) => (
          <Button key={key} small primary={want === key} outline={want !== key} label={t(thingTextKey('item', key))} onPress={() => setWant(key)} />
        ))}
      </View>
      <Field label={t('online-count')} value={wantCount} onChangeText={setWantCount} keyboardType="number-pad" />
      <Button
        outline
        disabled={!item}
        label={t('online-trade-offer')}
        onPress={() =>
          item &&
          void act(async () => {
            await hub.online.offerTrade(friend, { kind: 'item', key: item, count: amount }, { kind: 'item', key: want, count: wantAmount });
            await hub.pocket.load();
            hub.changed();
            setDone('online-trade-sent');
          })
        }
      />
      {error ? <ErrorText>{t(error)}</ErrorText> : done ? <Text style={styles.note}>{t(done)}</Text> : null}
    </View>
  );
}

// ---- Events and the raid ----

function EventsPage() {
  const { t } = useTranslation();
  const hub = useHub();
  const events = useLoad(() => hub.online.events());
  const [error, act] = useAction();
  if (events.error) return <Failed code={events.error} />;
  const list = events.data?.events;
  if (!list) return <Text style={styles.note}>{t('online-loading')}</Text>;
  if (list.length === 0) return <EmptyCard title={t('online-events-none-title')} note={t('online-events-none-note')} icon="calendar" />;
  const day = today();
  return (
    <View style={{ gap: space.s4 }}>
      <Text style={styles.meta}>{t('online-events-unverified')}</Text>
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      {list.map((e) => (
        <Card key={e.id}>
          <Text style={styles.label}>{e.title}</Text>
          <Text style={styles.note}>{t(`online-event-${e.metric}`, { goal: e.goal })}</Text>
          <ProgressBar ratio={ratio(e.progress, e.goal)} done={e.progress >= e.goal} />
          <Text style={styles.meta}>{t('online-event-progress', { progress: e.progress, goal: e.goal, yours: e.yours })}</Text>
          <Text style={styles.meta}>{t(eventRunning(e, day) ? 'online-event-until' : day < e.starts_on ? 'online-event-from' : 'online-event-ended', { start: e.starts_on, end: e.ends_on })}</Text>
          <RewardText reward={e.reward} />
          {e.claimed ? <Text style={styles.meta}>{t('online-claimed')}</Text> : null}
          {eventClaimable(e) ? <Button primary label={t('online-claim')} onPress={() => void act(async () => (await hub.online.claimEvent(e.id), events.reload()))} /> : null}
        </Card>
      ))}
    </View>
  );
}

function RaidPage({ onBoard }: { onBoard: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const raid = useLoad(() => hub.online.raid());
  const [damage, setDamage] = useState<number | null>(null);
  const [error, act] = useAction();
  if (raid.error) return <Failed code={raid.error} />;
  if (!raid.data) return <Text style={styles.note}>{t('online-loading')}</Text>;
  const r = raid.data.raid;
  if (!r) return <EmptyCard title={t('online-raid-none-title')} note={t('online-raid-none-note')} icon="dungeon" />;
  const day = today();
  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <View style={{ alignItems: 'center' }}>
          <CreatureArt species={r.species} rarity="legendary" size={140} silhouette={r.remaining === 0} />
        </View>
        <Text style={styles.subheading}>{r.title}</Text>
        <Text style={styles.note}>{t('online-raid-boss', { name: t(creatureTextKey(r.species)), level: r.level })}</Text>
        <ProgressBar ratio={ratio(r.remaining, r.health)} done={r.remaining === 0} />
        <Text style={styles.meta}>{t(r.remaining === 0 ? 'online-raid-defeated' : 'online-raid-health', { remaining: r.remaining, health: r.health })}</Text>
        <Text style={styles.meta}>{t('online-raid-ends', { day: r.ends_on })}</Text>
        <Text style={styles.meta}>{t('online-raid-yours', { damage: r.your_damage })}</Text>
        <RewardText reward={r.reward} />
      </Card>
      <Text style={styles.note}>{t('online-raid-how')}</Text>
      {damage !== null ? <Text style={styles.label}>{t('online-raid-hit', { damage })}</Text> : null}
      {error ? <ErrorText>{t(error === 'online-error-generic' ? 'online-raid-no-team' : error)}</ErrorText> : null}
      <Button
        primary
        disabled={!raidHittable(r, day)}
        label={t(r.hit_today ? 'online-raid-hit-today' : 'online-raid-attack')}
        onPress={() =>
          void act(async () => {
            const hit = await hub.online.attackRaid();
            setDamage(hit.damage);
            raid.set({ raid: hit.raid });
          })
        }
      />
      {raidClaimable(r) ? <Button primary label={t('online-claim')} onPress={() => void act(async () => (await hub.online.claimRaid(r.id), raid.reload()))} /> : null}
      <Button outline label={t('online-raid-board')} onPress={onBoard} />
    </View>
  );
}

// ---- Shared recipes ----

function RecipesPage({ onOpen }: { onOpen: (recipe: number) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [search, setSearch] = useState('');
  const list = useLoad(() => hub.online.recipes(search));
  const [sharing, setSharing] = useState(false);
  const [error, act] = useAction();
  const mine = hub.recipes
    .entries()
    .filter((e) => 'server' in e.target)
    .map((e) => ({ id: (e.target as { server: number }).server, title: e.data.title }));
  return (
    <View style={{ gap: space.s4 }}>
      <Field label={t('online-recipes-search')} value={search} onChangeText={setSearch} onSubmitEditing={list.reload} returnKeyType="search" />
      <Button outline label={t('online-recipes-find')} onPress={list.reload} />
      <Button outline label={t(sharing ? 'action-cancel' : 'online-recipes-share')} onPress={() => setSharing(!sharing)} />
      {sharing ? (
        <Card>
          <Text style={styles.note}>{t('online-recipes-share-note')}</Text>
          {mine.length === 0 ? <Text style={styles.note}>{t('online-recipes-mine-empty')}</Text> : null}
          {mine.map((r) => (
            <ListRow
              key={r.id}
              icon="recipes"
              title={r.title}
              onPress={() =>
                void act(async () => {
                  await hub.online.shareRecipe(r.id);
                  setSharing(false);
                  list.reload();
                })
              }
            />
          ))}
        </Card>
      ) : null}
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      {list.error ? <Failed code={list.error} /> : null}
      {list.data && list.data.recipes.length === 0 ? <Text style={styles.note}>{t('online-recipes-empty')}</Text> : null}
      {list.data?.recipes.map((r) => (
        <ListRow key={r.id} icon="recipes" title={r.title} meta={t('online-recipe-by', { name: r.author, instance: r.instance, count: r.cooks })} onPress={() => onOpen(r.id)} />
      ))}
    </View>
  );
}

function SharedRecipePage({ recipe, onCopied }: { recipe: number; onCopied: (row: string) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const shared = useLoad(() => hub.online.recipe(recipe));
  const [error, act] = useAction();
  if (shared.error) return <Failed code={shared.error} />;
  const s = shared.data;
  if (!s) return <Text style={styles.note}>{t('online-loading')}</Text>;
  return (
    <View style={{ gap: space.s3 }}>
      <Text style={styles.subheading}>{s.summary.title}</Text>
      <Text style={styles.meta}>{t('online-recipe-by', { name: s.summary.author, instance: s.summary.instance, count: s.summary.cooks })}</Text>
      {s.recipe.description ? <Text style={styles.note}>{s.recipe.description}</Text> : null}
      <Heading small>{t('online-recipe-ingredients')}</Heading>
      {s.recipe.ingredient_groups.flatMap((g) => g.ingredients).map((i, n) => (
        <Text key={n} style={styles.note}>
          {[i.amount ?? '', i.unit ?? '', i.name].filter((x) => x !== '').join(' ')}
        </Text>
      ))}
      <Heading small>{t('online-recipe-steps')}</Heading>
      {s.recipe.step_groups.flatMap((g) => g.steps).map((step, n) => (
        <Text key={n} style={styles.note}>
          {n + 1}. {step}
        </Text>
      ))}
      {error ? <ErrorText>{t(error)}</ErrorText> : null}
      {s.summary.mine ? (
        <Text style={styles.meta}>{t('online-recipe-yours')}</Text>
      ) : (
        <Button
          primary
          label={t('online-recipe-copy')}
          onPress={() =>
            void act(async () => {
              const copy = await hub.online.copyRecipe(recipe, randomUUID());
              await hub.syncAll();
              onCopied(`s${copy.id}`);
            })
          }
        />
      )}
      <Text style={styles.meta}>{t('online-recipe-copy-note')}</Text>
    </View>
  );
}
