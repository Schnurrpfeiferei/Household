import { router } from '@inertiajs/react';
import { useState } from 'react';
import Layout from '../../admin/Layout';
import type { HubConnection, HubEvent, HubInstance, HubRaid, HubReward } from '../../admin/types';
import { Badge, Button, Card, Field, fmtDate, fmtNumber, inputClass, td, th } from '../../admin/ui';

interface Props {
    connection: HubConnection;
    /** This server runs with HUB_ENABLED, so it is a Hub too. */
    is_hub: boolean;
    instances: HubInstance[];
    events: HubEvent[];
    raids: HubRaid[];
    /** SECRETS_KEY is set; connecting stores the signing key as a secret. */
    secrets_key: boolean;
    catalog: { species: string[]; chests: string[]; pieces: string[] };
}

const label = (key: string) => key.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase());
const rewardLabel = (r: HubReward) => `${label(r.key)} ${r.kind === 'chest' ? 'chest' : '(furniture)'}`;
const today = () => new Date().toISOString().slice(0, 10);
const thisMonday = () => {
    const d = new Date();
    d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
    return d.toISOString().slice(0, 10);
};
const inDays = (days: number) => {
    const d = new Date();
    d.setUTCDate(d.getUTCDate() + days);
    return d.toISOString().slice(0, 10);
};

export default function Online(props: Props) {
    return (
        <Layout title="Online">
            <div className="space-y-6">
                <ConnectionCard {...props} />
                {props.is_hub ? (
                    <>
                        <InstancesCard instances={props.instances} />
                        <EventsCard events={props.events} catalog={props.catalog} />
                        <RaidsCard raids={props.raids} catalog={props.catalog} />
                    </>
                ) : null}
            </div>
        </Layout>
    );
}

function ConnectionCard({ connection, is_hub, secrets_key }: Props) {
    const [mode, setMode] = useState<'own' | 'remote'>(is_hub ? 'own' : 'remote');
    const [name, setName] = useState('');
    const [url, setUrl] = useState(connection.default_url);
    const [domain, setDomain] = useState(window.location.hostname);
    const [email, setEmail] = useState('');
    const status = connection.status;

    if (connection.connected) {
        return (
            <Card
                title="Hub connection"
                note="People on this server can now join online play in the app, under Online in the menu. Nobody shares anything until they join."
                action={<Badge tone="green">Connected</Badge>}
            >
                <dl className="grid gap-3 text-sm sm:grid-cols-2">
                    <div>
                        <dt className="text-slate-500">Hub</dt>
                        <dd>{connection.url ?? 'This server (its own Hub)'}</dd>
                    </div>
                    {status ? (
                        <>
                            <div>
                                <dt className="text-slate-500">Name at the Hub</dt>
                                <dd>{status.name}</dd>
                            </div>
                            <div>
                                <dt className="text-slate-500">Domain check</dt>
                                <dd>
                                    {status.verified ? (
                                        <Badge tone="green">Passed</Badge>
                                    ) : (
                                        <Badge tone="amber">Not passed yet</Badge>
                                    )}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-slate-500">Ranked play</dt>
                                <dd>
                                    {status.ranked ? (
                                        <Badge tone="green">Yes</Badge>
                                    ) : status.probation_until_ms ? (
                                        <Badge tone="amber">From {fmtDate(status.probation_until_ms)}</Badge>
                                    ) : (
                                        <Badge tone="slate">After the domain check</Badge>
                                    )}
                                </dd>
                            </div>
                        </>
                    ) : (
                        <div>
                            <dt className="text-slate-500">Status</dt>
                            <dd>
                                <Badge tone="red">The Hub did not answer</Badge>
                            </dd>
                        </div>
                    )}
                </dl>
                {status && !status.verified ? (
                    <p className="mt-4 text-sm text-slate-500">
                        The Hub checks that this server answers at https://{status.domain}/.well-known/household-hub.
                        Make sure the domain points here, then run the check again.
                    </p>
                ) : null}
                <div className="mt-4 flex flex-wrap gap-2">
                    {status && !status.verified ? (
                        <Button
                            kind="primary"
                            onClick={() => router.post('/admin/online/verify', {}, { preserveScroll: true })}
                        >
                            Run the domain check
                        </Button>
                    ) : null}
                    <Button
                        kind="danger"
                        onClick={() => {
                            if (window.confirm('Disconnect from the Hub? Everyone who joined has to join again later.'))
                                router.delete('/admin/online', { preserveScroll: true });
                        }}
                    >
                        Disconnect
                    </Button>
                </div>
            </Card>
        );
    }

    const ready =
        name.trim() !== '' && (mode === 'own' || (url.trim() !== '' && domain.trim() !== '' && email.trim() !== ''));
    return (
        <Card
            title="Hub connection"
            note="This server plays offline. Connect it to a Hub to let people here join online play: duels, leaderboards, leagues, friends, events, the raid and shared recipes. Each person still decides for themselves."
            action={<Badge tone="slate">Offline</Badge>}
        >
            {!secrets_key ? (
                <p className="mb-4 rounded-lg bg-amber-50 px-3 py-2 text-sm text-amber-900 dark:bg-amber-500/10 dark:text-amber-200">
                    Set SECRETS_KEY on the server first: the key this server signs its calls with is kept as a secret.
                </p>
            ) : null}
            {is_hub ? (
                <div
                    role="radiogroup"
                    aria-label="Which Hub"
                    className="mb-4 inline-flex rounded-lg border border-slate-300 p-0.5 dark:border-slate-700"
                >
                    {(['own', 'remote'] as const).map((m) => (
                        <button
                            key={m}
                            type="button"
                            role="radio"
                            aria-checked={mode === m}
                            onClick={() => setMode(m)}
                            className={`rounded-md px-4 py-1.5 text-sm font-medium ${
                                mode === m
                                    ? 'bg-indigo-600 text-white'
                                    : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'
                            }`}
                        >
                            {m === 'own' ? 'This server is the Hub' : 'Another Hub'}
                        </button>
                    ))}
                </div>
            ) : null}
            <div className="grid gap-4 sm:grid-cols-2">
                <Field label="Name others see">
                    <input
                        className={inputClass}
                        value={name}
                        maxLength={60}
                        onChange={(e) => setName(e.target.value)}
                    />
                </Field>
                {mode === 'remote' ? (
                    <>
                        <Field label="Hub address">
                            <input
                                className={inputClass}
                                value={url}
                                placeholder="https://hub.example.org"
                                onChange={(e) => setUrl(e.target.value)}
                            />
                        </Field>
                        <Field label="This server's domain">
                            <input className={inputClass} value={domain} onChange={(e) => setDomain(e.target.value)} />
                        </Field>
                        <Field label="Contact email for the Hub's admin">
                            <input
                                className={inputClass}
                                type="email"
                                value={email}
                                onChange={(e) => setEmail(e.target.value)}
                            />
                        </Field>
                    </>
                ) : null}
            </div>
            <p className="mt-3 text-sm text-slate-500">
                {mode === 'own'
                    ? 'Good for a group of friends: this server keeps the boards and fights the duels itself.'
                    : 'The Hub checks that the domain answers with this server, and ranked play starts after a week.'}
            </p>
            <Button
                kind="primary"
                className="mt-4"
                disabled={!ready || !secrets_key}
                onClick={() =>
                    router.put(
                        '/admin/online',
                        mode === 'own'
                            ? { url: null, domain: null, email: null, name: name.trim() }
                            : { url: url.trim(), domain: domain.trim(), email: email.trim(), name: name.trim() },
                        { preserveScroll: true },
                    )
                }
            >
                Connect
            </Button>
        </Card>
    );
}

function InstancesCard({ instances }: { instances: HubInstance[] }) {
    return (
        <Card
            title="Servers at this Hub"
            note="A ban refuses every call of a server, and its domain and email cannot register again."
        >
            <div className="overflow-x-auto">
                <table className="w-full">
                    <thead>
                        <tr>
                            <th className={th}>Server</th>
                            <th className={th}>Contact</th>
                            <th className={th}>Status</th>
                            <th className={th}>Failed checks</th>
                            <th className={th} />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                        {instances.map((i) => (
                            <tr key={i.id}>
                                <td className={td}>
                                    <div className="font-medium">{i.name}</div>
                                    <div className="text-xs text-slate-500">{i.local ? 'This server' : i.domain}</div>
                                </td>
                                <td className={td}>{i.local ? '' : i.email}</td>
                                <td className={td}>
                                    {i.banned ? (
                                        <Badge tone="red">Banned{i.ban_reason ? `: ${i.ban_reason}` : ''}</Badge>
                                    ) : i.verified_at_ms ? (
                                        <Badge tone="green">Verified</Badge>
                                    ) : (
                                        <Badge tone="amber">Domain not checked</Badge>
                                    )}
                                </td>
                                <td className={td}>{fmtNumber(i.flags)}</td>
                                <td className={`${td} text-right`}>
                                    {i.local ? null : i.banned ? (
                                        <Button
                                            onClick={() =>
                                                router.put(
                                                    `/admin/online/instances/${i.id}/ban`,
                                                    {},
                                                    { preserveScroll: true },
                                                )
                                            }
                                        >
                                            Lift ban
                                        </Button>
                                    ) : (
                                        <Button
                                            kind="danger"
                                            onClick={() => {
                                                const reason = window.prompt(`Why is ${i.name} banned?`);
                                                if (reason && reason.trim())
                                                    router.put(
                                                        `/admin/online/instances/${i.id}/ban`,
                                                        { reason: reason.trim() },
                                                        { preserveScroll: true },
                                                    );
                                            }}
                                        >
                                            Ban
                                        </Button>
                                    )}
                                </td>
                            </tr>
                        ))}
                        {instances.length === 0 ? (
                            <tr>
                                <td className={`${td} text-slate-400`} colSpan={5}>
                                    No servers yet.
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </div>
        </Card>
    );
}

function RewardPicker({
    value,
    onChange,
    catalog,
}: {
    value: HubReward;
    onChange: (r: HubReward) => void;
    catalog: Props['catalog'];
}) {
    const options = [
        ...catalog.chests.map((key) => ({ kind: 'chest' as const, key })),
        ...catalog.pieces.map((key) => ({ kind: 'piece' as const, key })),
    ];
    return (
        <Field label="Reward">
            <select
                className={inputClass}
                value={`${value.kind}:${value.key}`}
                onChange={(e) => {
                    const [kind, key] = e.target.value.split(':');
                    onChange({ kind: kind as HubReward['kind'], key });
                }}
            >
                {options.map((o) => (
                    <option key={`${o.kind}:${o.key}`} value={`${o.kind}:${o.key}`}>
                        {rewardLabel(o)}
                    </option>
                ))}
            </select>
        </Field>
    );
}

const METRICS = { tasks_done: 'Tasks done', meals_cooked: 'Meals cooked', quests_done: 'Quests done' } as const;

function EventsCard({ events, catalog }: { events: HubEvent[]; catalog: Props['catalog'] }) {
    const [title, setTitle] = useState('');
    const [metric, setMetric] = useState<HubEvent['metric']>('meals_cooked');
    const [goal, setGoal] = useState(100);
    const [startsOn, setStartsOn] = useState(thisMonday());
    const [weeks, setWeeks] = useState(1);
    const [reward, setReward] = useState<HubReward>({ kind: 'chest', key: catalog.chests[0] ?? 'wooden' });
    return (
        <Card
            title="Global events"
            note="A goal everyone reaches together, counted from the weekly numbers people share. Those who added to it take the reward."
        >
            <div className="grid gap-4 sm:grid-cols-3">
                <Field label="Title">
                    <input
                        className={inputClass}
                        value={title}
                        maxLength={80}
                        onChange={(e) => setTitle(e.target.value)}
                    />
                </Field>
                <Field label="What counts">
                    <select
                        className={inputClass}
                        value={metric}
                        onChange={(e) => setMetric(e.target.value as HubEvent['metric'])}
                    >
                        {Object.entries(METRICS).map(([k, v]) => (
                            <option key={k} value={k}>
                                {v}
                            </option>
                        ))}
                    </select>
                </Field>
                <Field label="Goal">
                    <input
                        className={inputClass}
                        type="number"
                        min={1}
                        value={goal}
                        onChange={(e) => setGoal(Number(e.target.value))}
                    />
                </Field>
                <Field label="Starts on (a Monday)">
                    <input
                        className={inputClass}
                        type="date"
                        value={startsOn}
                        onChange={(e) => setStartsOn(e.target.value)}
                    />
                </Field>
                <Field label="Weeks">
                    <select className={inputClass} value={weeks} onChange={(e) => setWeeks(Number(e.target.value))}>
                        {[1, 2, 3, 4].map((w) => (
                            <option key={w} value={w}>
                                {w}
                            </option>
                        ))}
                    </select>
                </Field>
                <RewardPicker value={reward} onChange={setReward} catalog={catalog} />
            </div>
            <Button
                kind="primary"
                className="mt-4"
                disabled={title.trim() === '' || goal < 1}
                onClick={() =>
                    router.post(
                        '/admin/online/events',
                        { title: title.trim(), metric, goal, starts_on: startsOn, weeks, reward },
                        { preserveScroll: true, onSuccess: () => setTitle('') },
                    )
                }
            >
                Create event
            </Button>
            <ul className="mt-5 divide-y divide-slate-100 dark:divide-slate-800">
                {events.map((e) => (
                    <li key={e.id} className="flex flex-wrap items-center justify-between gap-2 py-3 text-sm">
                        <span>
                            <span className="font-medium">{e.title}</span> · {METRICS[e.metric]},{' '}
                            {fmtNumber(e.progress)} of {fmtNumber(e.goal)} · {e.starts_on} to {e.ends_on}
                        </span>
                        <span className="text-slate-500">{rewardLabel(e.reward)}</span>
                    </li>
                ))}
                {events.length === 0 ? <li className="py-3 text-sm text-slate-400">No events yet.</li> : null}
            </ul>
        </Card>
    );
}

function RaidsCard({ raids, catalog }: { raids: HubRaid[]; catalog: Props['catalog'] }) {
    const [title, setTitle] = useState('');
    const [species, setSpecies] = useState(catalog.species[0] ?? '');
    const [level, setLevel] = useState(20);
    const [health, setHealth] = useState(50000);
    const [endsOn, setEndsOn] = useState(inDays(7));
    const [reward, setReward] = useState<HubReward>({
        kind: 'chest',
        key: catalog.chests[1] ?? catalog.chests[0] ?? 'silver',
    });
    const running = raids.some((r) => r.remaining > 0 && r.ends_on >= today());
    return (
        <Card
            title="Ghost raid"
            note="One boss with a health pool everyone shares. Each person fights it once a day with their arena team; when it falls, everyone who hit it takes the reward. One raid at a time, starting today."
        >
            <div className="grid gap-4 sm:grid-cols-3">
                <Field label="Title">
                    <input
                        className={inputClass}
                        value={title}
                        maxLength={80}
                        onChange={(e) => setTitle(e.target.value)}
                    />
                </Field>
                <Field label="Boss">
                    <select className={inputClass} value={species} onChange={(e) => setSpecies(e.target.value)}>
                        {catalog.species.map((s) => (
                            <option key={s} value={s}>
                                {label(s)}
                            </option>
                        ))}
                    </select>
                </Field>
                <Field label="Level (1 to 30)">
                    <input
                        className={inputClass}
                        type="number"
                        min={1}
                        max={30}
                        value={level}
                        onChange={(e) => setLevel(Number(e.target.value))}
                    />
                </Field>
                <Field label="Health pool">
                    <input
                        className={inputClass}
                        type="number"
                        min={1}
                        value={health}
                        onChange={(e) => setHealth(Number(e.target.value))}
                    />
                </Field>
                <Field label="Ends on">
                    <input
                        className={inputClass}
                        type="date"
                        value={endsOn}
                        onChange={(e) => setEndsOn(e.target.value)}
                    />
                </Field>
                <RewardPicker value={reward} onChange={setReward} catalog={catalog} />
            </div>
            {running ? (
                <p className="mt-3 text-sm text-amber-700 dark:text-amber-300">
                    A raid is running; a new one can start once it ends or falls.
                </p>
            ) : null}
            <Button
                kind="primary"
                className="mt-4"
                disabled={running || title.trim() === '' || health < 1}
                onClick={() =>
                    router.post(
                        '/admin/online/raids',
                        { title: title.trim(), species, level, health, ends_on: endsOn, reward },
                        { preserveScroll: true, onSuccess: () => setTitle('') },
                    )
                }
            >
                Start raid
            </Button>
            <ul className="mt-5 divide-y divide-slate-100 dark:divide-slate-800">
                {raids.map((r) => (
                    <li key={r.id} className="flex flex-wrap items-center justify-between gap-2 py-3 text-sm">
                        <span>
                            <span className="font-medium">{r.title}</span> · {label(r.species)}, level {r.level} ·{' '}
                            {fmtNumber(r.remaining)} of {fmtNumber(r.health)} left · {r.starts_on} to {r.ends_on}
                        </span>
                        {r.remaining === 0 ? (
                            <Badge tone="green">Defeated</Badge>
                        ) : (
                            <span className="text-slate-500">{rewardLabel(r.reward)}</span>
                        )}
                    </li>
                ))}
                {raids.length === 0 ? <li className="py-3 text-sm text-slate-400">No raids yet.</li> : null}
            </ul>
        </Card>
    );
}
