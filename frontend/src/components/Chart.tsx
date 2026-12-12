import { useState } from "react";

interface Props { a: number[]; b: number[]; labelA: string; labelB: string; view: "indexed" | "raw" }
const W = 720, H = 240, L = 44, R = 12, T = 12, B = 24;

export default function RelativeChart({ a, b, labelA, labelB, view }: Props) {
  const [hover, setHover] = useState<number | null>(null);
  const n = Math.min(a.length, b.length);
  if (n < 2) return <div className="empty">Not enough aligned observations to draw a chart.</div>;
  const tx = (s: number[]) => (view === "indexed" ? s.slice(0, n).map((v) => (v / s[0] - 1) * 100) : s.slice(0, n));
  const sa = tx(a), sb = tx(b);
  const all = [...sa, ...sb];
  const lo = Math.min(...all), hi = Math.max(...all), pad = (hi - lo || 1) * 0.1;
  const y = (v: number) => T + (1 - (v - (lo - pad)) / (hi - lo + 2 * pad)) * (H - T - B);
  const x = (i: number) => L + (i / (n - 1)) * (W - L - R);
  const path = (s: number[]) => s.map((v, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join("");
  const fmt = (v: number) => (view === "indexed" ? `${v >= 0 ? "+" : ""}${v.toFixed(2)}%` : v.toFixed(2));
  const ticks = [0, 1, 2, 3, 4].map((k) => lo - pad + ((hi - lo + 2 * pad) * k) / 4);
  const last = n - 1, i = hover ?? last;
  return (
    <div>
      <svg viewBox={`0 0 ${W} ${H}`} className="chart" role="img" aria-label={`${labelA} versus ${labelB}, ${view} view`}
        onMouseLeave={() => setHover(null)}
        onMouseMove={(e) => { const r = e.currentTarget.getBoundingClientRect(); setHover(Math.max(0, Math.min(last, Math.round(((((e.clientX - r.left) / r.width) * W) - L) / (W - L - R) * last)))); }}>
        {ticks.map((t) => (<g key={t}><line x1={L} x2={W - R} y1={y(t)} y2={y(t)} className="grid" /><text x={L - 6} y={y(t) + 3} textAnchor="end" className="axis">{fmt(t)}</text></g>))}
        {view === "indexed" && lo < 0 && hi > 0 && <line x1={L} x2={W - R} y1={y(0)} y2={y(0)} className="zero" />}
        <path d={path(sa)} className="line a" /><path d={path(sb)} className="line b" />
        {[0, Math.floor(last / 2), last].map((k) => <text key={k} x={x(k)} y={H - 6} textAnchor="middle" className="axis">Bar {k + 1}</text>)}
        {hover !== null && <line x1={x(i)} x2={x(i)} y1={T} y2={H - B} className="zero" />}
      </svg>
      <div className="legend mono">
        <span className="a">— {labelA} {fmt(sa[i])}</span><span className="b">— {labelB} {fmt(sb[i])}</span>
        <span className="muted">{n} aligned bars{hover !== null ? ` · bar ${i + 1}` : ""}</span>
      </div>
    </div>
  );
}
