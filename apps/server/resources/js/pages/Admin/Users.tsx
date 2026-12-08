import { router } from '@inertiajs/react';
import { useState } from 'react';
import Layout from '../../admin/Layout';
import type { AdminUser, Paged } from '../../admin/types';
import { Badge, Button, Card, Field, Pager, SearchBox, fmtDate, fmtDateTime, inputClass, td, th } from '../../admin/ui';

export default function Users({ users, search }: { users: Paged & { users: AdminUser[] }; search: string }) {
    const [deleting, setDeleting] = useState<AdminUser | null>(null);
    const [typed, setTyped] = useState('');
    return (
        <Layout title="Users" action={<SearchBox path="/admin/users" value={search} />}>
            <Card>
                <div className="overflow-x-auto">
                    <table className="w-full">
                        <caption className="sr-only">All accounts</caption>
                        <thead className="border-b border-slate-200 dark:border-slate-800">
                            <tr>
                                <th className={th}>Name</th>
                                <th className={th}>Households</th>
                                <th className={th}>Joined</th>
                                <th className={th}>Last seen</th>
                                <th className={th}>Sessions</th>
                                <th className={th}>
                                    <span className="sr-only">Actions</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                            {users.users.map((user) => (
                                <tr key={user.id}>
                                    <td className={td}>
                                        <span className="font-medium">{user.name}</span>{' '}
                                        {user.is_admin ? <Badge tone="indigo">Admin</Badge> : null}{' '}
                                        {user.banned ? <Badge tone="red">Banned</Badge> : null}
                                    </td>
                                    <td className={td}>
                                        {user.households.length > 0 ? (
                                            user.households.join(', ')
                                        ) : (
                                            <span className="text-slate-400">none</span>
                                        )}
                                    </td>
                                    <td className={td}>{fmtDate(user.created_ms)}</td>
                                    <td className={td}>
                                        {user.last_seen_ms ? (
                                            fmtDateTime(user.last_seen_ms)
                                        ) : (
                                            <span className="text-slate-400">never</span>
                                        )}
                                    </td>
                                    <td className={td}>{user.sessions}</td>
                                    <td className={`${td} text-right`}>
                                        {user.is_admin ? null : (
                                            <div className="flex justify-end gap-2">
                                                <Button
                                                    onClick={() =>
                                                        router.put(
                                                            `/admin/users/${user.id}/ban`,
                                                            { banned: !user.banned },
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    aria-label={`${user.banned ? 'Unban' : 'Ban'} ${user.name}`}
                                                >
                                                    {user.banned ? 'Unban' : 'Ban'}
                                                </Button>
                                                <Button
                                                    kind="danger"
                                                    onClick={() => {
                                                        setTyped('');
                                                        setDeleting(user);
                                                    }}
                                                    aria-label={`Delete ${user.name}`}
                                                >
                                                    Delete
                                                </Button>
                                            </div>
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {users.users.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-3 py-10 text-center text-sm text-slate-400">
                                        No accounts found.
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <Pager paged={users} path="/admin/users" search={search} />
            </Card>

            {deleting ? (
                <div
                    role="dialog"
                    aria-modal="true"
                    aria-label={`Delete ${deleting.name}`}
                    className="fixed inset-0 z-20 grid place-items-center bg-slate-900/50 px-6"
                >
                    <form
                        className="w-full max-w-md space-y-4 rounded-2xl bg-white p-6 shadow-xl dark:bg-slate-900"
                        onSubmit={(event) => {
                            event.preventDefault();
                            router.delete(`/admin/users/${deleting.id}`, {
                                data: { confirm: typed },
                                onFinish: () => setDeleting(null),
                            });
                        }}
                    >
                        <h2 className="text-lg font-semibold">Delete {deleting.name}?</h2>
                        <p className="text-sm text-slate-600 dark:text-slate-300">
                            This removes the account, its sessions, its chat messages and everything it created, in
                            households too. A household left without members is deleted. It cannot be undone.
                        </p>
                        <Field label={`Type "${deleting.name}" to confirm`}>
                            <input
                                autoFocus
                                value={typed}
                                onChange={(e) => setTyped(e.target.value)}
                                className={inputClass}
                            />
                        </Field>
                        <div className="flex justify-end gap-2">
                            <Button onClick={() => setDeleting(null)}>Cancel</Button>
                            <Button kind="danger" type="submit" disabled={typed !== deleting.name}>
                                Delete account
                            </Button>
                        </div>
                    </form>
                </div>
            ) : null}
        </Layout>
    );
}
