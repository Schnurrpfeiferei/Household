import { router } from '@inertiajs/react';
import Layout from '../../admin/Layout';
import { BarList, ChartCard, Donut, LineChart, Tile, palette } from '../../admin/charts';
import type { Overview } from '../../admin/types';

const RANGES = [7, 30, 90];

export default function Dashboard({ overview: o }: { overview: Overview }) {
    const sum = (points: { value: number }[]) => points.reduce((a, p) => a + p.value, 0);
    return (
        <Layout
            title="Overview"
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
                            onClick={() => router.get('/admin', { days }, { preserveScroll: true })}
                            className={`rounded-md px-3 py-1 text-xs font-medium ${
                                o.days === days
                                    ? 'bg-indigo-600 text-white'
                                    : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'
                            }`}
                        >
                            {days} days
                        </button>
                    ))}
                </div>
            }
        >
            <div className="grid grid-cols-2 gap-4 lg:grid-cols-5">
                <Tile
                    label="Accounts"
                    value={o.accounts}
                    color={palette.indigo}
                    hint={`${sum(o.new_accounts)} new in ${o.days} days`}
                />
                <Tile
                    label="Households"
                    value={o.households}
                    color={palette.sky}
                    hint={`${sum(o.new_households)} new in ${o.days} days`}
                />
                <Tile label="Active today" value={o.active_today} color={palette.emerald} />
                <Tile label="Open invites" value={o.open_invites} color={palette.amber} />
                <Tile label="Banned" value={o.banned} color={palette.rose} />
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <ChartCard
                    title="New accounts"
                    note={`Per day, last ${o.days} days`}
                    series={[{ name: 'New accounts', color: palette.indigo, points: o.new_accounts }]}
                >
                    <LineChart series={[{ name: 'New accounts', color: palette.indigo, points: o.new_accounts }]} />
                </ChartCard>
                <ChartCard
                    title="Active accounts"
                    note={`Accounts seen per day, last ${o.days} days`}
                    series={[{ name: 'Active accounts', color: palette.emerald, points: o.active_accounts }]}
                >
                    <LineChart
                        series={[{ name: 'Active accounts', color: palette.emerald, points: o.active_accounts }]}
                    />
                </ChartCard>
                <ChartCard
                    title="New households"
                    note={`Per day, last ${o.days} days`}
                    series={[{ name: 'New households', color: palette.sky, points: o.new_households }]}
                >
                    <LineChart series={[{ name: 'New households', color: palette.sky, points: o.new_households }]} />
                </ChartCard>
                <ChartCard
                    title="Recipe imports"
                    note={`Finished and failed jobs per day, last ${o.days} days`}
                    series={[
                        { name: 'Done', color: palette.violet, points: o.imports_done },
                        { name: 'Failed', color: palette.rose, points: o.imports_failed },
                    ]}
                >
                    <LineChart
                        series={[
                            { name: 'Done', color: palette.violet, points: o.imports_done },
                            { name: 'Failed', color: palette.rose, points: o.imports_failed },
                        ]}
                    />
                </ChartCard>
                <ChartCard
                    title="What people keep"
                    note="Entries on the server, by kind (counts only)"
                    series={[{ name: 'Entries', color: palette.amber, points: o.content }]}
                >
                    <BarList points={o.content} color={palette.amber} />
                </ChartCard>
                <ChartCard
                    title="Household sizes"
                    note="Households by number of members"
                    series={[{ name: 'Households', color: palette.indigo, points: o.household_sizes }]}
                >
                    {o.household_sizes.length > 0 ? (
                        <Donut points={o.household_sizes} unit="households" />
                    ) : (
                        <p className="py-10 text-center text-sm text-slate-400">No households yet.</p>
                    )}
                </ChartCard>
            </div>
        </Layout>
    );
}
