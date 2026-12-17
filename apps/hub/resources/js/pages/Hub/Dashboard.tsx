import { router } from '@inertiajs/react';
import { BarList, ChartCard, LineChart, Tile, palette } from '../../hub/charts';
import Layout from '../../hub/Layout';
import type { Overview } from '../../hub/types';

const RANGES = [7, 30, 90];

export default function Dashboard({ admin, overview: o }: { admin: string; overview: Overview }) {
    const sum = (points: { value: number }[]) => points.reduce((a, p) => a + p.value, 0);
    return (
        <Layout
            title={`Overview`}
            action={
                <div
                    role="group"
                    aria-label="Range"
                    className="inline-flex rounded-lg border border-slate-300 p-0.5 dark:border-slate-700"
                >
                    {RANGES.map((days) => (
                        <button
                            key={days}
                            type="button"
                            aria-pressed={o.days === days}
                            onClick={() => router.get('/', { days }, { preserveScroll: true })}
                            className={`rounded-md px-3 py-1 text-xs font-medium ${
                                o.days === days
                                    ? 'bg-emerald-600 text-white'
                                    : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'
                            }`}
                        >
                            {days} days
                        </button>
                    ))}
                </div>
            }
        >
            <p className="mb-4 text-sm text-slate-500">Signed in as {admin}.</p>
            <div className="grid grid-cols-2 gap-4 lg:grid-cols-5">
                <Tile
                    label="Servers"
                    value={o.servers}
                    color={palette.emerald}
                    hint={`${sum(o.new_servers)} new in ${o.days} days`}
                />
                <Tile label="Ranked servers" value={o.ranked} color={palette.sky} hint={`${o.verified} verified`} />
                <Tile
                    label="Players"
                    value={o.players}
                    color={palette.indigo}
                    hint={`${sum(o.new_players)} new in ${o.days} days`}
                />
                <Tile label="Share their numbers" value={o.sharing} color={palette.amber} />
                <Tile label="Banned servers" value={o.banned} color={palette.rose} />
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <ChartCard
                    title="New players"
                    note={`Per day, last ${o.days} days`}
                    series={[{ name: 'New players', color: palette.indigo, points: o.new_players }]}
                >
                    <LineChart series={[{ name: 'New players', color: palette.indigo, points: o.new_players }]} />
                </ChartCard>
                <ChartCard
                    title="Duels"
                    note={`Fought per day, last ${o.days} days`}
                    series={[{ name: 'Duels', color: palette.violet, points: o.duels }]}
                >
                    <LineChart series={[{ name: 'Duels', color: palette.violet, points: o.duels }]} />
                </ChartCard>
                <ChartCard
                    title="New servers"
                    note={`Registered per day, last ${o.days} days`}
                    series={[{ name: 'New servers', color: palette.emerald, points: o.new_servers }]}
                >
                    <LineChart series={[{ name: 'New servers', color: palette.emerald, points: o.new_servers }]} />
                </ChartCard>
                <ChartCard
                    title="Raid hits"
                    note={`Hits on the ghost raid per day, last ${o.days} days`}
                    series={[{ name: 'Raid hits', color: palette.rose, points: o.raid_hits }]}
                >
                    <LineChart series={[{ name: 'Raid hits', color: palette.rose, points: o.raid_hits }]} />
                </ChartCard>
                <ChartCard
                    title="Players per server"
                    note="The servers with the most players"
                    series={[{ name: 'Players', color: palette.sky, points: o.players_per_server }]}
                >
                    {o.players_per_server.length > 0 ? (
                        <BarList points={o.players_per_server} color={palette.sky} capitalize={false} />
                    ) : (
                        <p className="py-10 text-center text-sm text-slate-400">No players yet.</p>
                    )}
                </ChartCard>
            </div>
        </Layout>
    );
}
