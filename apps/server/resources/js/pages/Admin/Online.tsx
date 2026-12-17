import { router } from '@inertiajs/react';
import { useState } from 'react';
import Layout from '../../admin/Layout';
import type { HubConnection } from '../../admin/types';
import { Badge, Button, Card, Field, fmtDate, inputClass } from '../../admin/ui';

interface Props {
    connection: HubConnection;
    /** SECRETS_KEY is set; connecting stores the signing key as a secret. */
    secrets_key: boolean;
    /** The host (and port) of APP_URL, offered as this server's domain. */
    domain: string;
}

export default function Online(props: Props) {
    return (
        <Layout title="Online">
            <div className="space-y-6">
                <ConnectionCard {...props} />
            </div>
        </Layout>
    );
}

function ConnectionCard({ connection, secrets_key, domain: appDomain }: Props) {
    const [name, setName] = useState('');
    const [url, setUrl] = useState(connection.default_url);
    const [domain, setDomain] = useState(appDomain || window.location.host);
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
                        <dd>{connection.url}</dd>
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
                        The Hub checks that this server answers at https://{status.domain}
                        /.well-known/household-hub. Make sure the domain points here, then run the check again.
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

    const ready = [name, url, domain, email].every((v) => v.trim() !== '');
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
            <div className="grid gap-4 sm:grid-cols-2">
                <Field label="Name others see">
                    <input
                        className={inputClass}
                        value={name}
                        maxLength={60}
                        onChange={(e) => setName(e.target.value)}
                    />
                </Field>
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
            </div>
            <p className="mt-3 text-sm text-slate-500">
                The Hub checks that the domain answers with this server. Ranked play starts after the Hub's probation, a
                week unless its admin says otherwise.
            </p>
            <Button
                kind="primary"
                className="mt-4"
                disabled={!ready || !secrets_key}
                onClick={() =>
                    router.put(
                        '/admin/online',
                        {
                            url: url.trim(),
                            domain: domain.trim(),
                            email: email.trim(),
                            name: name.trim(),
                        },
                        { preserveScroll: true },
                    )
                }
            >
                Connect
            </Button>
        </Card>
    );
}
