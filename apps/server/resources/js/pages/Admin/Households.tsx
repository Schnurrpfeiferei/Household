import { Link } from '@inertiajs/react';
import Layout from '../../admin/Layout';
import type { AdminHousehold, Paged } from '../../admin/types';
import { Card, Pager, SearchBox, fmtDate, fmtNumber, td, th } from '../../admin/ui';

export default function Households({
    households,
    search,
}: {
    households: Paged & { households: AdminHousehold[] };
    search: string;
}) {
    return (
        <Layout title="Households" action={<SearchBox path="/admin/households" value={search} />}>
            <Card>
                <div className="overflow-x-auto">
                    <table className="w-full">
                        <caption className="sr-only">All households</caption>
                        <thead className="border-b border-slate-200 dark:border-slate-800">
                            <tr>
                                <th className={th}>Name</th>
                                <th className={th}>Members</th>
                                <th className={th}>Owners</th>
                                <th className={th}>Entries</th>
                                <th className={th}>Created</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                            {households.households.map((h) => (
                                <tr key={h.id} className="hover:bg-slate-50 dark:hover:bg-slate-800/50">
                                    <td className={td}>
                                        <Link
                                            href={`/admin/households/${h.id}`}
                                            className="font-medium text-indigo-600 hover:underline dark:text-indigo-300"
                                        >
                                            {h.name}
                                        </Link>
                                    </td>
                                    <td className={td}>{h.members}</td>
                                    <td className={td}>{h.owners.join(', ')}</td>
                                    <td className={td}>{fmtNumber(h.items)}</td>
                                    <td className={td}>{fmtDate(h.created_ms)}</td>
                                </tr>
                            ))}
                            {households.households.length === 0 ? (
                                <tr>
                                    <td colSpan={5} className="px-3 py-10 text-center text-sm text-slate-400">
                                        No households found.
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <Pager paged={households} path="/admin/households" search={search} />
            </Card>
        </Layout>
    );
}
