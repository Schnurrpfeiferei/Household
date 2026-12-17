import { router } from '@inertiajs/react';
import { useState } from 'react';
import { RewardPicker, rewardLabel, thisMonday } from '../../hub/catalog';
import Layout from '../../hub/Layout';
import type { Catalog, HubEvent, HubReward } from '../../hub/types';
import { Button, Card, Field, fmtNumber, inputClass } from '../../hub/ui';

export default function Events({ events, catalog }: { events: HubEvent[]; catalog: Catalog }) {
    return (
        <Layout title="Events">
            <EventsCard events={events} catalog={catalog} />
        </Layout>
    );
}

const METRICS = { tasks_done: 'Tasks done', meals_cooked: 'Meals cooked', quests_done: 'Quests done' } as const;

function EventsCard({ events, catalog }: { events: HubEvent[]; catalog: Catalog }) {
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
                        '/events',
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
