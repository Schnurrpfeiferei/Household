import { router } from '@inertiajs/react';
import Layout from '../../hub/Layout';
import type { HubInstance } from '../../hub/types';
import { Badge, Button, Card, fmtDate, fmtNumber, td, th } from '../../hub/ui';

/** The household servers that registered, with ban and probation. */
export default function Servers({ servers }: { servers: HubInstance[] }) {
    const now = Date.now();
    const inProbation = (i: HubInstance) => i.probation_until_ms !== null && i.probation_until_ms > now;
    return (
        <Layout title="Servers">
            <Card
                title="Servers at this Hub"
                note="A new server proves its domain, then waits out a probation before ranked play. A ban refuses every call of a server, and its domain and email cannot register again."
            >
                <div className="overflow-x-auto">
                    <table className="w-full">
                        <thead>
                            <tr>
                                <th className={th}>Server</th>
                                <th className={th}>Contact</th>
                                <th className={th}>Registered</th>
                                <th className={th}>Status</th>
                                <th className={th}>Failed checks</th>
                                <th className={th} />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                            {servers.map((i) => (
                                <tr key={i.id}>
                                    <td className={td}>
                                        <div className="font-medium">{i.name}</div>
                                        <div className="text-xs text-slate-500">{i.domain}</div>
                                    </td>
                                    <td className={td}>{i.email}</td>
                                    <td className={td}>{fmtDate(i.created_at_ms)}</td>
                                    <td className={td}>
                                        {i.banned ? (
                                            <Badge tone="red">Banned{i.ban_reason ? `: ${i.ban_reason}` : ''}</Badge>
                                        ) : !i.verified_at_ms ? (
                                            <Badge tone="amber">Domain not checked</Badge>
                                        ) : inProbation(i) ? (
                                            <Badge tone="amber">
                                                In probation until {fmtDate(i.probation_until_ms ?? 0)}
                                            </Badge>
                                        ) : (
                                            <Badge tone="green">Ranked</Badge>
                                        )}
                                    </td>
                                    <td className={td}>{fmtNumber(i.flags)}</td>
                                    <td className={`${td} space-x-2 whitespace-nowrap text-right`}>
                                        {!i.banned && i.verified_at_ms && inProbation(i) ? (
                                            <Button
                                                onClick={() =>
                                                    router.post(
                                                        `/servers/${i.id}/probation`,
                                                        {},
                                                        { preserveScroll: true },
                                                    )
                                                }
                                            >
                                                End probation
                                            </Button>
                                        ) : null}
                                        {i.banned ? (
                                            <Button
                                                onClick={() =>
                                                    router.put(`/servers/${i.id}/ban`, {}, { preserveScroll: true })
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
                                                            `/servers/${i.id}/ban`,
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
                            {servers.length === 0 ? (
                                <tr>
                                    <td className={`${td} text-slate-400`} colSpan={6}>
                                        No servers yet. A household server's admin connects it on their admin page with
                                        this Hub's address.
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
            </Card>
        </Layout>
    );
}
