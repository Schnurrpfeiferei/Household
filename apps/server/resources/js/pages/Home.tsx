import { Head } from '@inertiajs/react';

interface Props {
    name: string;
    version: string;
}

export default function Home({ name, version }: Props) {
    return (
        <>
            <Head title={name} />
            <div className="flex min-h-screen items-center justify-center bg-white px-6 text-gray-900">
                <main className="max-w-md">
                    <h1 className="text-2xl font-semibold">{name}</h1>
                    <p className="mt-2 text-gray-700">The server is running.</p>
                    <a href="/admin" className="mt-4 inline-block text-sm font-medium text-blue-700 underline">
                        Admin dashboard
                    </a>
                    <p className="mt-6 text-sm text-gray-700">Laravel for Rust {version}</p>
                </main>
            </div>
        </>
    );
}
