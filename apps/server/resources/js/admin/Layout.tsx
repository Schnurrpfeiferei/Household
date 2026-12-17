import { Head, Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { ErrorBanner } from './ui';

const nav = [
    { href: '/admin', label: 'Overview', icon: 'M3 12l9-9 9 9M5 10v10h5v-6h4v6h5V10' },
    { href: '/admin/users', label: 'Users', icon: 'M16 11a4 4 0 10-8 0 4 4 0 008 0zM4 21a8 8 0 0116 0' },
    { href: '/admin/households', label: 'Households', icon: 'M3 21V9l9-6 9 6v12M9 21v-7h6v7' },
    {
        href: '/admin/online',
        label: 'Online',
        icon: 'M12 3a9 9 0 100 18 9 9 0 000-18zM3 12h18M12 3c2.5 2.5 3.5 5.5 3.5 9s-1 6.5-3.5 9c-2.5-2.5-3.5-5.5-3.5-9s1-6.5 3.5-9z',
    },
    {
        href: '/admin/settings',
        label: 'Settings',
        icon: 'M12 15a3 3 0 100-6 3 3 0 000 6zM19 12a7 7 0 00-.1-1.2l2-1.5-2-3.4-2.4 1a7 7 0 00-2-1.2L14 3h-4l-.4 2.7a7 7 0 00-2 1.2l-2.4-1-2 3.4 2 1.5A7 7 0 005 12a7 7 0 00.1 1.2l-2 1.5 2 3.4 2.4-1a7 7 0 002 1.2L10 21h4l.4-2.7a7 7 0 002-1.2l2.4 1 2-3.4-2-1.5c.1-.4.2-.8.2-1.2z',
    },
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
    const active = (href: string) => (href === '/admin' ? path === href : path.startsWith(href));
    return (
        <div className="min-h-screen bg-slate-50 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
            <Head title={`${title} · Admin`} />
            <aside className="fixed inset-y-0 left-0 hidden w-60 flex-col border-r border-slate-200 bg-white px-4 py-6 md:flex dark:border-slate-800 dark:bg-slate-900">
                <div className="mb-8 flex items-center gap-2 px-2">
                    <span className="grid h-8 w-8 place-items-center rounded-lg bg-gradient-to-br from-indigo-500 to-violet-500 text-sm font-bold text-white">
                        H
                    </span>
                    <span className="font-semibold">Household</span>
                    <span className="ml-auto rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wide text-slate-500 dark:bg-slate-800">
                        Admin
                    </span>
                </div>
                <nav className="flex-1 space-y-1" aria-label="Admin">
                    {nav.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            aria-current={active(item.href) ? 'page' : undefined}
                            className={`flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition ${
                                active(item.href)
                                    ? 'bg-indigo-50 text-indigo-700 dark:bg-indigo-500/15 dark:text-indigo-300'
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
                    onClick={() => router.post('/admin/logout')}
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
                                onClick={() => router.post('/admin/logout')}
                                className="text-sm text-slate-500 hover:underline md:hidden"
                            >
                                Sign out
                            </button>
                        </div>
                    </div>
                    <nav
                        className="mx-auto mt-3 flex max-w-6xl gap-4 overflow-x-auto text-sm md:hidden"
                        aria-label="Admin"
                    >
                        {nav.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                className={active(item.href) ? 'font-semibold text-indigo-600' : 'text-slate-500'}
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
