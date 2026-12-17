import { Head, Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Logo } from './Brand';
import { ErrorBanner } from './ui';

export const nav = [
    { href: '/', label: 'Overview', icon: 'M3 12l9-9 9 9M5 10v10h5v-6h4v6h5V10' },
    { href: '/servers', label: 'Servers', icon: 'M4 5h16v6H4zM4 13h16v6H4zM8 8h.01M8 16h.01' },
    { href: '/players', label: 'Players', icon: 'M16 11a4 4 0 10-8 0 4 4 0 008 0zM4 21a8 8 0 0116 0' },
    { href: '/events', label: 'Events', icon: 'M8 3v4M16 3v4M4 9h16M5 5h14v16H5z' },
    { href: '/raids', label: 'Raids', icon: 'M12 3l2.5 5 5.5.8-4 3.9.9 5.5-4.9-2.6-4.9 2.6.9-5.5-4-3.9 5.5-.8z' },
];

export default function Layout({
    title,
    children,
    action,
}: {
    title: string;
    children: ReactNode;
    action?: ReactNode;
}) {
    const { url } = usePage();
    const path = url.split('?')[0];
    const active = (href: string) => (href === '/' ? path === href : path.startsWith(href));
    return (
        <div className="min-h-screen bg-slate-50 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
            <Head title={`${title} · Hub`} />
            <aside className="fixed inset-y-0 left-0 hidden w-60 flex-col border-r border-slate-200 bg-white px-4 py-6 md:flex dark:border-slate-800 dark:bg-slate-900">
                <div className="mb-8 flex items-center gap-2 px-2">
                    <Logo small />
                    <span className="font-semibold">Household</span>
                    <span className="ml-auto rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wide text-slate-500 dark:bg-slate-800">
                        Hub
                    </span>
                </div>
                <nav className="flex-1 space-y-1" aria-label="Hub">
                    {nav.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            aria-current={active(item.href) ? 'page' : undefined}
                            className={`flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition ${
                                active(item.href)
                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300'
                                    : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'
                            }`}
                        >
                            <svg
                                viewBox="0 0 24 24"
                                className="h-5 w-5"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="1.8"
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                aria-hidden
                            >
                                <path d={item.icon} />
                            </svg>
                            {item.label}
                        </Link>
                    ))}
                </nav>
                <button
                    type="button"
                    onClick={() => router.post('/logout')}
                    className="rounded-lg px-3 py-2 text-left text-sm font-medium text-slate-500 hover:bg-slate-100 dark:hover:bg-slate-800"
                >
                    Sign out
                </button>
            </aside>
            <div className="md:pl-60">
                <header className="sticky top-0 z-10 border-b border-slate-200 bg-slate-50/85 px-6 py-4 backdrop-blur dark:border-slate-800 dark:bg-slate-950/85">
                    <div className="mx-auto flex max-w-6xl items-center justify-between gap-4">
                        <h1 className="text-xl font-semibold">{title}</h1>
                        <div className="flex items-center gap-3">
                            {action}
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                className="text-sm text-slate-500 hover:underline md:hidden"
                            >
                                Sign out
                            </button>
                        </div>
                    </div>
                    <nav
                        className="mx-auto mt-3 flex max-w-6xl gap-4 overflow-x-auto text-sm md:hidden"
                        aria-label="Hub"
                    >
                        {nav.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                className={active(item.href) ? 'font-semibold text-emerald-600' : 'text-slate-500'}
                            >
                                {item.label}
                            </Link>
                        ))}
                    </nav>
                </header>
                <main className="mx-auto max-w-6xl px-6 py-6">
                    <ErrorBanner />
                    {children}
                </main>
            </div>
        </div>
    );
}
