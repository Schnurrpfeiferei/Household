import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import Layout from '../../admin/Layout';
import type { AdminHousehold, AdminMember } from '../../admin/types';
import { Badge, Button, Card, Field, fmtDate, fmtNumber, inputClass } from '../../admin/ui';

export default function Household({ detail }: { detail: { household: AdminHousehold; members: AdminMember[] } }) {
    const { household: h, members } = detail;
    const [open, setOpen] = useState(false);
    const [typed, setTyped] = useState('');
    return (
        <Layout
            title={h.name}
            action={
                <Link href="/admin/households" className="text-sm text-indigo-600 hover:underline dark:text-indigo-300">
                    All households
                </Link>
            }
        >
            <div className="grid gap-6 lg:grid-cols-3">
                <Card title="Members" note="Entries are counted, never shown.">
                    <ul className="divide-y divide-slate-100 dark:divide-slate-800">
                        {members.map((m) => (
                            <li key={m.id} className="flex items-center justify-between py-2.5 text-sm">
                                <span className="font-medium">{m.name}</span>
                                <Badge tone={m.is_owner ? 'indigo' : 'slate'}>{m.is_owner ? 'Owner' : 'Member'}</Badge>
                            </li>
                        ))}
                    </ul>
                </Card>
                <Card title="Details">
                    <dl className="space-y-3 text-sm">
                        <div className="flex justify-between">
                            <dt className="text-slate-500">Created</dt>
                            <dd>{fmtDate(h.created_ms)}</dd>
                        </div>
                        <div className="flex justify-between">
                            <dt className="text-slate-500">Members</dt>
                            <dd>{h.members}</dd>
                        </div>
                        <div className="flex justify-between">
                            <dt className="text-slate-500">Entries</dt>
                            <dd>{fmtNumber(h.items)}</dd>
                        </div>
                    </dl>
                </Card>
                <Card title="Danger zone">
                    <p className="mb-3 text-sm text-slate-600 dark:text-slate-300">
                        Deleting a household removes everything in it for all members. It cannot be undone.
                    </p>
                    {open ? (
                        <form
                            className="space-y-3"
                            onSubmit={(event) => {
                                event.preventDefault();
                                router.delete(`/admin/households/${h.id}`, { data: { confirm: typed } });
                            }}
                        >
                            <Field label={`Type "${h.name}" to confirm`}>
                                <input
                                    autoFocus
                                    value={typed}
                                    onChange={(e) => setTyped(e.target.value)}
                                    className={inputClass}
                                />
                            </Field>
                            <div className="flex gap-2">
                                <Button onClick={() => setOpen(false)}>Cancel</Button>
                                <Button kind="danger" type="submit" disabled={typed !== h.name}>
                                    Delete household
                                </Button>
                            </div>
                        </form>
                    ) : (
                        <Button kind="danger" onClick={() => setOpen(true)}>
                            Delete household
                        </Button>
                    )}
                </Card>
            </div>
        </Layout>
    );
}
