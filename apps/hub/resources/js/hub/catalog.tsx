import type { Catalog, HubReward } from './types';
import { Field, inputClass } from './ui';

export const label = (key: string) => key.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase());
export const rewardLabel = (r: HubReward) => `${label(r.key)} ${r.kind === 'chest' ? 'chest' : '(furniture)'}`;
export const today = () => new Date().toISOString().slice(0, 10);
export const thisMonday = () => {
    const d = new Date();
    d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
    return d.toISOString().slice(0, 10);
};
export const inDays = (days: number) => {
    const d = new Date();
    d.setUTCDate(d.getUTCDate() + days);
    return d.toISOString().slice(0, 10);
};

export function RewardPicker({
    value,
    onChange,
    catalog,
}: {
    value: HubReward;
    onChange: (r: HubReward) => void;
    catalog: Catalog;
}) {
    const options = [
        ...catalog.chests.map((key) => ({ kind: 'chest' as const, key })),
        ...catalog.pieces.map((key) => ({ kind: 'piece' as const, key })),
    ];
    return (
        <Field label="Reward">
            <select
                className={inputClass}
                value={`${value.kind}:${value.key}`}
                onChange={(e) => {
                    const [kind, key] = e.target.value.split(':');
                    onChange({ kind: kind as HubReward['kind'], key });
                }}
            >
                {options.map((o) => (
                    <option key={`${o.kind}:${o.key}`} value={`${o.kind}:${o.key}`}>
                        {rewardLabel(o)}
                    </option>
                ))}
            </select>
        </Field>
    );
}
