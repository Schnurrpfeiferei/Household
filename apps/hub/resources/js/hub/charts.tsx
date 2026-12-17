import { useId, useState } from 'react';
import type { ReactNode } from 'react';
import type { Point } from './types';
import { Card, fmtNumber } from './ui';

export const palette = {
    indigo: '#6366f1',
    emerald: '#10b981',
    amber: '#f59e0b',
    rose: '#f43f5e',
    sky: '#0ea5e9',
    violet: '#8b5cf6',
};

export interface Series {
    name: string;
    color: string;
    points: Point[];
}

/** A chart with its legend and a table of the same numbers behind a toggle. */
export function ChartCard({
    title,
    note,
    series,
    children,
}: {
    title: string;
    note?: string;
    series: Series[];
    children: ReactNode;
}) {
    const [table, setTable] = useState(false);
    const labels = series[0]?.points.map((p) => p.label) ?? [];
    return (
        <Card
            title={title}
            note={note}
            action={
                <button
                    type="button"
                    onClick={() => setTable(!table)}
                    aria-pressed={table}
                    className="rounded-md px-2 py-1 text-xs text-slate-500 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800"
                >
                    {table ? 'Show chart' : 'Show table'}
                </button>
            }
        >
            {table ? (
                <div className="max-h-56 overflow-auto">
                    <table className="w-full text-sm">
                        <caption className="sr-only">{title}</caption>
                        <thead>
                            <tr className="text-left text-xs text-slate-500">
                                <th className="py-1 pr-3 font-medium">{series.length > 0 ? 'Label' : ''}</th>
                                {series.map((s) => (
                                    <th key={s.name} className="py-1 pr-3 font-medium">
                                        {s.name}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody className="text-slate-800 dark:text-slate-200">
                            {labels.map((label, i) => (
                                <tr key={label} className="border-t border-slate-100 dark:border-slate-800">
                                    <td className="py-1 pr-3">{label}</td>
                                    {series.map((s) => (
                                        <td key={s.name} className="py-1 pr-3 tabular-nums">
                                            {fmtNumber(s.points[i]?.value ?? 0)}
                                        </td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            ) : (
                <>
                    {children}
                    {series.length > 1 ? (
                        <ul className="mt-3 flex flex-wrap gap-4 text-xs text-slate-600 dark:text-slate-300">
                            {series.map((s) => (
                                <li key={s.name} className="flex items-center gap-1.5">
                                    <span
                                        className="inline-block h-2.5 w-2.5 rounded-full"
                                        style={{ background: s.color }}
                                    />
                                    {s.name}
                                </li>
                            ))}
                        </ul>
                    ) : null}
                </>
            )}
        </Card>
    );
}

const W = 640;
const H = 220;
const PAD = { top: 12, right: 12, bottom: 24, left: 32 };

/** Lines over days with a soft fill, a hover readout and gridlines. */
export function LineChart({ series }: { series: Series[] }) {
    const id = useId();
    const [hover, setHover] = useState<number | null>(null);
    const n = series[0]?.points.length ?? 0;
    const max = Math.max(1, ...series.flatMap((s) => s.points.map((p) => p.value)));
    const top = niceMax(max);
    const x = (i: number) => PAD.left + (n <= 1 ? 0 : (i * (W - PAD.left - PAD.right)) / (n - 1));
    const y = (v: number) => PAD.top + (1 - v / top) * (H - PAD.top - PAD.bottom);
    const ticks = [0, top / 2, top];
    const labelAt = [0, Math.floor((n - 1) / 2), n - 1].filter((v, i, a) => n > 0 && a.indexOf(v) === i);
    return (
        <div className="relative">
            <svg
                viewBox={`0 0 ${W} ${H}`}
                role="img"
                aria-label={series.map((s) => s.name).join(', ')}
                className="w-full"
                onMouseLeave={() => setHover(null)}
                onMouseMove={(event) => {
                    const box = event.currentTarget.getBoundingClientRect();
                    const px = ((event.clientX - box.left) / box.width) * W;
                    const i = Math.round(((px - PAD.left) / (W - PAD.left - PAD.right)) * (n - 1));
                    setHover(Math.min(n - 1, Math.max(0, i)));
                }}
            >
                <defs>
                    {series.map((s, k) => (
                        <linearGradient key={s.name} id={`${id}-${k}`} x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stopColor={s.color} stopOpacity="0.32" />
                            <stop offset="100%" stopColor={s.color} stopOpacity="0" />
                        </linearGradient>
                    ))}
                </defs>
                {ticks.map((t) => (
                    <g key={t}>
                        <line
                            x1={PAD.left}
                            x2={W - PAD.right}
                            y1={y(t)}
                            y2={y(t)}
                            className="stroke-slate-200 dark:stroke-slate-800"
                            strokeDasharray="3 4"
                        />
                        <text x={PAD.left - 6} y={y(t) + 4} textAnchor="end" className="fill-slate-400 text-[10px]">
                            {Math.round(t)}
                        </text>
                    </g>
                ))}
                {labelAt.map((i) => (
                    <text
                        key={i}
                        x={x(i)}
                        y={H - 6}
                        textAnchor={i === 0 ? 'start' : i === n - 1 ? 'end' : 'middle'}
                        className="fill-slate-400 text-[10px]"
                    >
                        {series[0]?.points[i]?.label.slice(5)}
                    </text>
                ))}
                {series.map((s, k) => {
                    const line = s.points.map((p, i) => `${i === 0 ? 'M' : 'L'}${x(i)},${y(p.value)}`).join(' ');
                    const area = `${line} L${x(n - 1)},${y(0)} L${x(0)},${y(0)} Z`;
                    return (
                        <g key={s.name}>
                            {n > 1 ? <path d={area} fill={`url(#${id}-${k})`} /> : null}
                            <path
                                d={line}
                                fill="none"
                                stroke={s.color}
                                strokeWidth="2.25"
                                strokeLinejoin="round"
                                strokeLinecap="round"
                            />
                        </g>
                    );
                })}
                {hover !== null ? (
                    <g>
                        <line
                            x1={x(hover)}
                            x2={x(hover)}
                            y1={PAD.top}
                            y2={H - PAD.bottom}
                            className="stroke-slate-300 dark:stroke-slate-600"
                        />
                        {series.map((s) => (
                            <circle
                                key={s.name}
                                cx={x(hover)}
                                cy={y(s.points[hover]?.value ?? 0)}
                                r="4"
                                fill={s.color}
                                className="stroke-white dark:stroke-slate-900"
                                strokeWidth="2"
                            />
                        ))}
                    </g>
                ) : null}
            </svg>
            {hover !== null ? (
                <div
                    className="pointer-events-none absolute top-0 rounded-lg bg-slate-900 px-2.5 py-1.5 text-xs text-white shadow-lg dark:bg-slate-100 dark:text-slate-900"
                    style={{
                        left: `${(x(hover) / W) * 100}%`,
                        transform: hover > n / 2 ? 'translateX(-105%)' : 'translateX(8px)',
                    }}
                >
                    <div className="font-medium">{series[0]?.points[hover]?.label}</div>
                    {series.map((s) => (
                        <div key={s.name} className="tabular-nums">
                            {series.length > 1 ? `${s.name}: ` : ''}
                            {fmtNumber(s.points[hover]?.value ?? 0)}
                        </div>
                    ))}
                </div>
            ) : null}
        </div>
    );
}

function niceMax(value: number): number {
    if (value <= 4) return 4;
    const pow = 10 ** Math.floor(Math.log10(value));
    for (const step of [1, 2, 2.5, 5, 10]) {
        if (value <= step * pow) return step * pow;
    }
    return 10 * pow;
}

/** Horizontal bars, largest first. */
export function BarList({
    points,
    color,
    capitalize = true,
}: {
    points: Point[];
    color: string;
    /** Off for labels such as domains, which are shown as they are. */
    capitalize?: boolean;
}) {
    const max = Math.max(1, ...points.map((p) => p.value));
    return (
        <ul className="space-y-3">
            {points.map((p) => (
                <li key={p.label}>
                    <div className="mb-1 flex justify-between text-xs text-slate-600 dark:text-slate-300">
                        <span className={capitalize ? 'capitalize' : undefined}>{p.label}</span>
                        <span className="tabular-nums">{fmtNumber(p.value)}</span>
                    </div>
                    <div className="h-2.5 overflow-hidden rounded-full bg-slate-100 dark:bg-slate-800">
                        <div
                            className="h-full rounded-full"
                            style={{ width: `${(p.value / max) * 100}%`, background: color }}
                        />
                    </div>
                </li>
            ))}
        </ul>
    );
}

/** A ring of shares with a legend; the total sits in the middle. */
export function Donut({ points, unit }: { points: Point[]; unit: string }) {
    const colors = [palette.indigo, palette.sky, palette.emerald, palette.amber, palette.rose];
    const total = points.reduce((sum, p) => sum + p.value, 0);
    const R = 52;
    const C = 2 * Math.PI * R;
    let offset = 0;
    return (
        <div className="flex items-center gap-6">
            <svg
                viewBox="0 0 140 140"
                role="img"
                aria-label={points.map((p) => `${p.label}: ${p.value}`).join(', ')}
                className="h-36 w-36 shrink-0 -rotate-90"
            >
                <circle
                    cx="70"
                    cy="70"
                    r={R}
                    fill="none"
                    strokeWidth="16"
                    className="stroke-slate-100 dark:stroke-slate-800"
                />
                {total > 0
                    ? points.map((p, i) => {
                          const length = (p.value / total) * C;
                          const circle = (
                              <circle
                                  key={p.label}
                                  cx="70"
                                  cy="70"
                                  r={R}
                                  fill="none"
                                  strokeWidth="16"
                                  stroke={colors[i % colors.length]}
                                  strokeDasharray={`${Math.max(0, length - 2)} ${C}`}
                                  strokeDashoffset={-offset}
                              />
                          );
                          offset += length;
                          return circle;
                      })
                    : null}
                <g className="rotate-90" style={{ transformOrigin: '70px 70px' }}>
                    <text
                        x="70"
                        y="68"
                        textAnchor="middle"
                        className="fill-slate-900 text-2xl font-semibold dark:fill-slate-100"
                    >
                        {fmtNumber(total)}
                    </text>
                    <text x="70" y="86" textAnchor="middle" className="fill-slate-400 text-[10px]">
                        {unit}
                    </text>
                </g>
            </svg>
            <ul className="space-y-1.5 text-xs text-slate-600 dark:text-slate-300">
                {points.map((p, i) => (
                    <li key={p.label} className="flex items-center gap-2">
                        <span
                            className="inline-block h-2.5 w-2.5 rounded-full"
                            style={{ background: colors[i % colors.length] }}
                        />
                        <span>
                            {p.label} {p.label === '1' ? 'member' : 'members'}
                        </span>
                        <span className="tabular-nums text-slate-400">{fmtNumber(p.value)}</span>
                    </li>
                ))}
            </ul>
        </div>
    );
}

export function Tile({ label, value, hint, color }: { label: string; value: number; hint?: string; color: string }) {
    return (
        <div className="relative overflow-hidden rounded-2xl border border-slate-200 bg-white p-5 shadow-sm dark:border-slate-800 dark:bg-slate-900">
            <div className="absolute inset-x-0 top-0 h-1" style={{ background: color }} />
            <p className="text-xs font-medium uppercase tracking-wide text-slate-500 dark:text-slate-400">{label}</p>
            <p className="mt-2 text-3xl font-semibold tabular-nums text-slate-900 dark:text-slate-50">
                {fmtNumber(value)}
            </p>
            {hint ? <p className="mt-1 text-xs text-slate-400">{hint}</p> : null}
        </div>
    );
}
