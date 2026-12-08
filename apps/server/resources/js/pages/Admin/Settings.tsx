import { router } from '@inertiajs/react';
import { useState } from 'react';
import Layout from '../../admin/Layout';
import type { AiJobState, AiPreset, AiSettings, Invite, SecretStatus, Secrets } from '../../admin/types';
import { Badge, Button, Card, Field, fmtDate, inputClass, useFlash } from '../../admin/ui';

interface Props {
    settings: { registration: 'open' | 'invite' };
    invites: Invite[];
    ai: AiSettings;
    secrets: Secrets;
}

const DAYS = [1, 7, 30];
const JOBS: Record<string, string> = {
    parsing: 'Reading recipes from text and pages',
    vision: 'Reading photos',
    transcription: 'Transcribing sound',
};

function statusBadge(status: SecretStatus) {
    if (status === 'set') return <Badge tone="green">Key stored</Badge>;
    if (status === 'unreadable') return <Badge tone="red">Unreadable, enter it again</Badge>;
    return <Badge tone="slate">No key</Badge>;
}

export default function Settings({ settings, invites, ai, secrets }: Props) {
    const { invite_token } = useFlash();
    const [days, setDays] = useState(7);
    const [copied, setCopied] = useState(false);
    const link = invite_token ? `${window.location.origin}/invite#${invite_token}` : null;
    const others = secrets.secrets.filter((s) => !s.name.startsWith('ai_key_'));
    return (
        <Layout title="Settings">
            <div className="space-y-6">
                <Card title="Registration" note="Who may create an account on this server.">
                    <div
                        role="radiogroup"
                        aria-label="Registration"
                        className="inline-flex rounded-lg border border-slate-300 p-0.5 dark:border-slate-700"
                    >
                        {(['invite', 'open'] as const).map((mode) => (
                            <button
                                key={mode}
                                type="button"
                                role="radio"
                                aria-checked={settings.registration === mode}
                                onClick={() =>
                                    router.put(
                                        '/admin/settings/registration',
                                        { registration: mode },
                                        { preserveScroll: true },
                                    )
                                }
                                className={`rounded-md px-4 py-1.5 text-sm font-medium ${
                                    settings.registration === mode
                                        ? 'bg-indigo-600 text-white'
                                        : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'
                                }`}
                            >
                                {mode === 'invite' ? 'Invite only' : 'Open'}
                            </button>
                        ))}
                    </div>
                    <p className="mt-3 text-sm text-slate-500">
                        {settings.registration === 'open'
                            ? 'Anyone who can reach the server may register.'
                            : 'Only people with an invite link may register.'}
                    </p>
                </Card>

                <Card
                    title="Invites"
                    note="A link works once. The server keeps only a hash of it, so it is shown only now."
                >
                    <div className="flex flex-wrap items-end gap-3">
                        <Field label="Valid for">
                            <select
                                value={days}
                                onChange={(e) => setDays(Number(e.target.value))}
                                className={inputClass}
                            >
                                {DAYS.map((d) => (
                                    <option key={d} value={d}>
                                        {d} {d === 1 ? 'day' : 'days'}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Button
                            kind="primary"
                            onClick={() => {
                                setCopied(false);
                                router.post('/admin/invites', { valid_days: days }, { preserveScroll: true });
                            }}
                        >
                            Create invite
                        </Button>
                    </div>
                    {link ? (
                        <div className="mt-4 rounded-xl border border-emerald-200 bg-emerald-50 p-4 dark:border-emerald-500/30 dark:bg-emerald-500/10">
                            <p className="text-sm font-medium text-emerald-900 dark:text-emerald-200">
                                New invite link
                            </p>
                            <p className="mt-1 break-all font-mono text-xs text-emerald-900 dark:text-emerald-200">
                                {link}
                            </p>
                            <Button
                                className="mt-3"
                                onClick={() => void navigator.clipboard.writeText(link).then(() => setCopied(true))}
                            >
                                {copied ? 'Copied' : 'Copy link'}
                            </Button>
                        </div>
                    ) : null}
                    <ul className="mt-5 divide-y divide-slate-100 dark:divide-slate-800">
                        {invites.map((invite) => (
                            <li key={invite.id} className="flex items-center justify-between py-3 text-sm">
                                <span>
                                    Created {fmtDate(invite.created_at_ms)}, expires {fmtDate(invite.expires_at_ms)}
                                </span>
                                <Button
                                    aria-label={`Cancel the invite created ${fmtDate(invite.created_at_ms)}`}
                                    onClick={() =>
                                        router.delete(`/admin/invites/${invite.id}`, { preserveScroll: true })
                                    }
                                >
                                    Cancel
                                </Button>
                            </li>
                        ))}
                        {invites.length === 0 ? (
                            <li className="py-3 text-sm text-slate-400">No open invites.</li>
                        ) : null}
                    </ul>
                </Card>

                <Card
                    title="AI for imports"
                    note={
                        ai.key_configured
                            ? 'Keys are stored encrypted and never shown again.'
                            : 'No SECRETS_KEY is set on the server, so no key can be saved.'
                    }
                >
                    <div className="grid gap-5 lg:grid-cols-3">
                        {ai.jobs.map((job) => (
                            <AiJob key={job.job} job={job} presets={ai.presets} keyConfigured={ai.key_configured} />
                        ))}
                    </div>
                </Card>

                {others.length > 0 ? (
                    <Card title="Other secrets" note="Write-only. The value is never shown.">
                        <ul className="divide-y divide-slate-100 dark:divide-slate-800">
                            {others.map((s) => (
                                <SecretRow
                                    key={s.name}
                                    name={s.name}
                                    status={s.status}
                                    enabled={secrets.key_configured}
                                />
                            ))}
                        </ul>
                    </Card>
                ) : null}
            </div>
        </Layout>
    );
}

function AiJob({ job, presets, keyConfigured }: { job: AiJobState; presets: AiPreset[]; keyConfigured: boolean }) {
    const [provider, setProvider] = useState(job.settings.provider);
    const [baseUrl, setBaseUrl] = useState(job.settings.base_url ?? '');
    const [model, setModel] = useState(job.settings.model ?? '');
    const [key, setKey] = useState('');
    const secret = `ai_key_${job.job}`;
    const preset = presets.find((p) => p.provider === provider);
    const choose = (next: string) => {
        setProvider(next);
        const p = presets.find((x) => x.provider === next);
        if (p) {
            setBaseUrl(p.base_url ?? '');
            setModel(p.model ?? '');
        }
    };
    return (
        <form
            className="space-y-3 rounded-xl border border-slate-200 p-4 dark:border-slate-800"
            onSubmit={(event) => {
                event.preventDefault();
                router.put(
                    `/admin/ai/${job.job}`,
                    { provider, base_url: baseUrl || null, model: model || null },
                    { preserveScroll: true },
                );
                if (key) {
                    router.put(
                        `/admin/secrets/${secret}`,
                        { action: 'replace', value: key },
                        { preserveScroll: true, onSuccess: () => setKey('') },
                    );
                }
            }}
        >
            <div className="flex items-start justify-between gap-2">
                <div>
                    <h3 className="text-sm font-semibold capitalize">{job.job}</h3>
                    <p className="text-xs text-slate-500">{JOBS[job.job]}</p>
                </div>
                {job.ready ? <Badge tone="green">Ready</Badge> : <Badge tone="amber">Not ready</Badge>}
            </div>
            <Field label="Provider">
                <select value={provider} onChange={(e) => choose(e.target.value)} className={inputClass}>
                    <option value="none">None</option>
                    {presets.map((p) => (
                        <option key={p.provider} value={p.provider}>
                            {p.provider}
                        </option>
                    ))}
                </select>
            </Field>
            {provider !== 'none' ? (
                <>
                    <Field label="Address">
                        <input
                            value={baseUrl}
                            onChange={(e) => setBaseUrl(e.target.value)}
                            className={inputClass}
                            placeholder="https://"
                        />
                    </Field>
                    <Field label="Model">
                        <input value={model} onChange={(e) => setModel(e.target.value)} className={inputClass} />
                    </Field>
                    {preset?.needs_key !== false ? (
                        <Field label="API key">
                            <input
                                type="password"
                                autoComplete="off"
                                value={key}
                                disabled={!keyConfigured}
                                onChange={(e) => setKey(e.target.value)}
                                placeholder={job.key === 'set' ? 'Stored, type to replace' : 'Paste the key'}
                                className={inputClass}
                            />
                        </Field>
                    ) : null}
                </>
            ) : null}
            <div className="flex flex-wrap items-center gap-2">
                <Button kind="primary" type="submit">
                    Save
                </Button>
                {statusBadge(job.key)}
                {job.key !== 'not_set' ? (
                    <Button
                        onClick={() =>
                            router.put(`/admin/secrets/${secret}`, { action: 'clear' }, { preserveScroll: true })
                        }
                    >
                        Remove key
                    </Button>
                ) : null}
            </div>
        </form>
    );
}

function SecretRow({ name, status, enabled }: { name: string; status: SecretStatus; enabled: boolean }) {
    const [value, setValue] = useState('');
    return (
        <li className="flex flex-wrap items-center gap-3 py-3 text-sm">
            <span className="min-w-40 font-mono text-xs">{name}</span>
            {statusBadge(status)}
            <input
                type="password"
                autoComplete="off"
                aria-label={`New value for ${name}`}
                value={value}
                disabled={!enabled}
                onChange={(e) => setValue(e.target.value)}
                className={`${inputClass} max-w-xs`}
            />
            <Button
                disabled={!value}
                onClick={() =>
                    router.put(
                        `/admin/secrets/${name}`,
                        { action: 'replace', value },
                        { preserveScroll: true, onSuccess: () => setValue('') },
                    )
                }
            >
                Replace
            </Button>
            {status !== 'not_set' ? (
                <Button
                    onClick={() => router.put(`/admin/secrets/${name}`, { action: 'clear' }, { preserveScroll: true })}
                >
                    Remove
                </Button>
            ) : null}
        </li>
    );
}
