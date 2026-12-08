import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button, ErrorBanner, Field, inputClass } from '../../admin/ui';

export default function Login() {
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [busy, setBusy] = useState(false);
    return (
        <div className="grid min-h-screen place-items-center bg-gradient-to-br from-slate-50 via-indigo-50 to-violet-100 px-6 dark:from-slate-950 dark:via-slate-900 dark:to-indigo-950">
            <Head title="Admin sign-in" />
            <form
                className="w-full max-w-sm rounded-2xl border border-slate-200 bg-white p-8 shadow-xl dark:border-slate-800 dark:bg-slate-900"
                onSubmit={(event) => {
                    event.preventDefault();
                    setBusy(true);
                    router.post('/admin/login', { email, password }, { onFinish: () => setBusy(false) });
                }}
            >
                <div className="mb-6 flex items-center gap-3">
                    <span className="grid h-10 w-10 place-items-center rounded-xl bg-gradient-to-br from-indigo-500 to-violet-500 font-bold text-white">
                        H
                    </span>
                    <div>
                        <h1 className="text-lg font-semibold text-slate-900 dark:text-slate-50">Household admin</h1>
                        <p className="text-xs text-slate-500">Sign in with the admin account.</p>
                    </div>
                </div>
                <ErrorBanner />
                <div className="space-y-4">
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
                    <Field label="Password">
                        <input
                            type="password"
                            autoComplete="current-password"
                            required
                            value={password}
                            onChange={(e) => setPassword(e.target.value)}
                            className={inputClass}
                        />
                    </Field>
                    <Button kind="primary" type="submit" disabled={busy} className="w-full">
                        Sign in
                    </Button>
                </div>
            </form>
        </div>
    );
}
