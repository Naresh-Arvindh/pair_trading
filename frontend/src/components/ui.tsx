import type { ReactNode } from "react";
import { useApp } from "../store";

export function PageHeader({ title, desc }: { title: string; desc: string }) {
  return (
    <header className="page-head">
      <div>
        <h1>{title}</h1>
        <p className="muted">{desc}</p>
      </div>
    </header>
  );
}
export const Card = ({ title, action, children, tag }: { title?: ReactNode; action?: ReactNode; tag?: string; children: ReactNode }) => (
  <section className="card">
    {(title || action) && <div className="card-head"><h2>{title}</h2>{tag && <span className="tag">{tag}</span>}{action}</div>}
    {children}
  </section>
);
export const Metric = ({ label, value, unit, note }: { label: string; value: string; unit?: string; note: string }) => (
  <div className="card metric">
    <div className="muted sm">{label}</div>
    <div className="mono big">{value}{unit && <small> {unit}</small>}</div>
    <div className="muted sm">{note}</div>
  </div>
);
export const Empty = ({ children }: { children: ReactNode }) => <div className="empty">{children}</div>;
export const Banner = ({ kind = "error", children, onRetry }: { kind?: "error" | "warn" | "info"; children: ReactNode; onRetry?: () => void }) => (
  <div className={`banner ${kind}`} role={kind === "error" ? "alert" : "status"}>
    <span>{children}</span>{onRetry && <button className="btn ghost" onClick={onRetry}>Retry</button>}
  </div>
);
export const Btn = ({ children, busy, className, ...p }: React.ButtonHTMLAttributes<HTMLButtonElement> & { busy?: boolean }) => (
  <button className={`btn ${className ?? ""}`.trim()} {...p} disabled={p.disabled || busy}>{busy ? "Working…" : children}</button>
);
export function EngineNote() {
  const { mode } = useApp();
  return mode === "demo"
    ? <></>
    : <></>;
}
export const Footer = () => (
  <footer ><span><EngineNote /></span><span></span></footer>
);
