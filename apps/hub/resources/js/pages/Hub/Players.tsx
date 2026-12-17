import Layout from '../../hub/Layout';
import type { PlayerPage } from '../../hub/types';
import { Badge, Card, Pager, SearchBox, fmtDate, fmtNumber, td, th } from '../../hub/ui';

/** The people of all servers who opted in, by their public names only. */
export default function Players({ players, search }: { players: PlayerPage; search: string }) {
    return (
        <Layout title="Players" action={<SearchBox path="/players" value={search} />}>
            <Card
                title="Players"
                note="People who opted in on their server. The Hub knows their public name, never their account."
            >
                <div className="overflow-x-auto">
                    <table className="w-full">
                        <thead>
                            <tr>
                                <th className={th}>Name</th>
                                <th className={th}>Friend code</th>
                                <th className={th}>Server</th>
                                <th className={th}>Rating</th>
                                <th className={th}>Duels</th>
                                <th className={th}>Joined</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                            {players.players.map((p) => (
                                <tr key={p.id}>
                                    <td className={td}>
                                        <span className="font-medium">{p.name}</span>{' '}
                                        {p.shares_stats ? <Badge tone="green">Shares numbers</Badge> : null}
                                    </td>
                                    <td className={`${td} font-mono`}>{p.friend_code}</td>
                                    <td className={td}>{p.server}</td>
                                    <td className={td}>{p.rating === null ? '–' : fmtNumber(p.rating)}</td>
                                    <td className={td}>{fmtNumber(p.duels)}</td>
                                    <td className={td}>{fmtDate(p.joined_at_ms)}</td>
                                </tr>
                            ))}
                            {players.players.length === 0 ? (
                                <tr>
                                    <td className={`${td} text-slate-400`} colSpan={6}>
                                        {search ? 'Nobody matches.' : 'Nobody has opted in yet.'}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <Pager paged={players} path="/players" search={search} />
            </Card>
        </Layout>
    );
}
