import Layout from '../../hub/Layout';
import { Card } from '../../hub/ui';

export default function Dashboard({ admin }: { admin: string }) {
    return (
        <Layout title="Overview">
            <Card title={`Welcome, ${admin}`}>
                <p className="text-sm text-slate-600 dark:text-slate-300">
                    This is the Hub. Household servers connect to it for online play.
                </p>
            </Card>
        </Layout>
    );
}
