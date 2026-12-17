import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { AuthCard } from '../../hub/Brand';
import { Button, ErrorBanner, Field, inputClass } from '../../hub/ui';

/** Sign-up, open only until the first account, which is the admin. */
export default function Register({ open }: { open: boolean }) {
    const [name, setName] = useState('');
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [busy, setBusy] = useState(false);
    if (!open) {
        return (
            <AuthCard subtitle="Sign-up is closed.">
                <Head title="Hub sign-up" />
                <p className="mb-6 text-sm text-slate-600 dark:text-slate-300">
                    This Hub already has its admin. Only the admin can sign in.
                </p>
                <Link href="/login" className="text-sm font-medium text-emerald-700 hover:underline">
                    Go to sign-in
                </Link>
            </AuthCard>
        );
    }
    return (
        <AuthCard subtitle="Create the admin account. The first account is the admin, and sign-up closes after it.">
            <Head title="Set up the Hub" />
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    setBusy(true);
                    router.post('/register', { name, email, password }, { onFinish: () => setBusy(false) });
                }}
            >
                <ErrorBanner />
                <div className="space-y-4">
                    <Field label="Name">
                        <input
                            autoComplete="name"
                            required
                            maxLength={100}
                            value={name}
                            onChange={(e) => setName(e.target.value)}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Email">
                        <input
                            type="email"
                            autoComplete="username"
                            required
                            value={email}
                            onChange={(e) => setEmail(e.target.value)}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Password (8 to 72 characters)">
                        <input
                            type="password"
                            autoComplete="new-password"
                            required
                            minLength={8}
                            value={password}
                            onChange={(e) => setPassword(e.target.value)}
                            className={inputClass}
                        />
                    </Field>
                    <Button kind="primary" type="submit" disabled={busy} className="w-full">
                        Create the admin account
                    </Button>
                </div>
            </form>
        </AuthCard>
    );
}
