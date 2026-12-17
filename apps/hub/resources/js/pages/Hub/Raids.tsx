import { router } from '@inertiajs/react';
import { useState } from 'react';
import { RewardPicker, inDays, label, rewardLabel, today } from '../../hub/catalog';
import Layout from '../../hub/Layout';
import type { Catalog, HubRaid, HubReward } from '../../hub/types';
import { Badge, Button, Card, Field, fmtNumber, inputClass } from '../../hub/ui';

export default function Raids({ raids, catalog }: { raids: HubRaid[]; catalog: Catalog }) {
    return (
        <Layout title="Raids">
            <RaidsCard raids={raids} catalog={catalog} />
        </Layout>
    );
}

function RaidsCard({ raids, catalog }: { raids: HubRaid[]; catalog: Catalog }) {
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
                        '/raids',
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
