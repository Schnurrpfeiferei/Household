import { router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { Flash, Paged } from './types';

export const fmtDate = (ms: number) => new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(ms);

export const fmtDateTime = (ms: number) =>
    new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(ms);

export const fmtNumber = (n: number) => new Intl.NumberFormat().format(n);

export function Card({
    title,
    note,
    children,
    action,
}: {
    title?: string;
    note?: string;
    children: ReactNode;
    action?: ReactNode;
}) {
    return (
        <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm dark:border-slate-800 dark:bg-slate-900">
            {title || action ? (
                <header className="mb-4 flex items-start justify-between gap-4">
                    <div>
                        {title ? (
                            <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">{title}</h2>
                        ) : null}
                        {note ? <p className="mt-0.5 text-xs text-slate-500 dark:text-slate-400">{note}</p> : null}
                    </div>
                    {action}
                </header>
            ) : null}
            {children}
        </section>
    );
}

const buttons = {
    primary: 'bg-emerald-600 text-white hover:bg-emerald-500 focus-visible:outline-emerald-600',
    plain: 'border border-slate-300 bg-white text-slate-800 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100 dark:hover:bg-slate-700',
    danger: 'bg-rose-600 text-white hover:bg-rose-500 focus-visible:outline-rose-600',
};

export function Button({
    kind = 'plain',
    ...props
}: { kind?: keyof typeof buttons } & React.ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button
            type="button"
            {...props}
            className={`inline-flex items-center justify-center rounded-lg px-3 py-1.5 text-sm font-medium transition focus-visible:outline-2 focus-visible:outline-offset-2 disabled:opacity-50 ${buttons[kind]} ${props.className ?? ''}`}
        />
    );
}

export function Field({ label, children }: { label: string; children: ReactNode }) {
    return (
        <label className="block text-sm">
            <span className="mb-1 block font-medium text-slate-700 dark:text-slate-300">{label}</span>
            {children}
        </label>
    );
}

export const inputClass =
    'w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 shadow-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-500/30 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100';

export function Badge({
    tone,
    children,
}: {
    tone: 'green' | 'red' | 'amber' | 'slate' | 'emerald';
    children: ReactNode;
}) {
    const tones = {
        green: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300',
        red: 'bg-rose-100 text-rose-800 dark:bg-rose-500/15 dark:text-rose-300',
        amber: 'bg-amber-100 text-amber-800 dark:bg-amber-500/15 dark:text-amber-300',
        slate: 'bg-slate-100 text-slate-700 dark:bg-slate-700/50 dark:text-slate-300',
        emerald: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300',
    };
    return (
        <span className={`inline-flex rounded-full px-2 py-0.5 text-xs font-medium ${tones[tone]}`}>{children}</span>
    );
}

/** The message a refused action left, and nothing else of the session. */
export function useFlash(): Flash {
    return (usePage().flash ?? {}) as Flash;
}

export function ErrorBanner() {
    const { error } = useFlash();
    if (!error) return null;
    return (
        <div
            role="alert"
            className="mb-4 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-sm text-rose-800 dark:border-rose-500/30 dark:bg-rose-500/10 dark:text-rose-200"
        >
            {error}
        </div>
    );
}

export function Pager({ paged, path, search }: { paged: Paged; path: string; search: string }) {
    const pages = Math.max(1, Math.ceil(paged.total / paged.per_page));
    const go = (page: number) => router.get(path, { search: search || undefined, page }, { preserveState: true });
    return (
        <div className="mt-4 flex items-center justify-between text-sm text-slate-500 dark:text-slate-400">
            <span>
                {fmtNumber(paged.total)} in total, page {paged.page} of {pages}
            </span>
            <div className="flex gap-2">
                <Button disabled={paged.page <= 1} onClick={() => go(paged.page - 1)}>
                    Previous
                </Button>
                <Button disabled={paged.page >= pages} onClick={() => go(paged.page + 1)}>
                    Next
                </Button>
            </div>
        </div>
    );
}

export function SearchBox({ path, value }: { path: string; value: string }) {
    return (
        <form
            role="search"
            onSubmit={(event) => {
                event.preventDefault();
                const data = new FormData(event.currentTarget);
                router.get(
                    path,
                    { search: ((data.get('search') as string | null) ?? '') || undefined },
                    { preserveState: true },
                );
            }}
        >
            <input
                key={value}
                name="search"
                defaultValue={value}
                placeholder="Search by name"
                aria-label="Search by name"
                className={`${inputClass} w-64`}
            />
        </form>
    );
}

export const th =
    'px-3 py-2 text-left text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400';
export const td = 'px-3 py-3 text-sm text-slate-800 dark:text-slate-200';
