import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { AuthCard } from '../../hub/Brand';
import { Button, ErrorBanner, Field, inputClass } from '../../hub/ui';

export default function Login() {
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [busy, setBusy] = useState(false);
    return (
        <AuthCard subtitle="Sign in with the admin account.">
            <Head title="Hub sign-in" />
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    setBusy(true);
                    router.post('/login', { email, password }, { onFinish: () => setBusy(false) });
                }}
            >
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
        </AuthCard>
    );
}
