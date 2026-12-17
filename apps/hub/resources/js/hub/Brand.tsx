import type { ReactNode } from 'react';

/** The card that the sign-in and sign-up pages sit in. */
export function AuthCard({ subtitle, children }: { subtitle: string; children: ReactNode }) {
    return (
        <div className="grid min-h-screen place-items-center bg-gradient-to-br from-slate-50 via-emerald-50 to-teal-100 px-6 dark:from-slate-950 dark:via-slate-900 dark:to-emerald-950">
            <div className="w-full max-w-sm rounded-2xl border border-slate-200 bg-white p-8 shadow-xl dark:border-slate-800 dark:bg-slate-900">
                <div className="mb-6 flex items-center gap-3">
                    <Logo />
                    <div>
                        <h1 className="text-lg font-semibold text-slate-900 dark:text-slate-50">Household Hub</h1>
                        <p className="text-xs text-slate-500">{subtitle}</p>
                    </div>
                </div>
                {children}
            </div>
        </div>
    );
}

export function Logo({ small = false }: { small?: boolean }) {
    return (
        <span
            className={`grid place-items-center bg-gradient-to-br from-emerald-500 to-teal-500 font-bold text-white ${
                small ? 'h-8 w-8 rounded-lg text-sm' : 'h-10 w-10 rounded-xl'
            }`}
        >
            H
        </span>
    );
}
