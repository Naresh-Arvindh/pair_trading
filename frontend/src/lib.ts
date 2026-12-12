import { useCallback, useState } from "react";

const cap = (w: string) => w.charAt(0) + w.slice(1).toLowerCase();
export const actionLabel = (a: string) => {
  const m = a.match(/^(LONG|SHORT)_A_(LONG|SHORT)_B$/);
  return m ? `${cap(m[1])} A / ${cap(m[2])} B` : cap(a.replace(/_/g, " "));
};
export const num = (v: number | null | undefined, d = 2) => (typeof v === "number" && Number.isFinite(v) ? v.toFixed(d) : "—");
export const latencyLabel = (ms: number | null | undefined) => {
  if (typeof ms !== "number" || !Number.isFinite(ms) || ms < 0) return "—";
  if (ms === 0) return "<1 ms";
  if (ms < 1) return `${Math.max(1, Math.round(ms * 1_000))} µs`;
  return `${ms.toFixed(2)} ms`;
};
export const universeLabel = (k: string) => (k === "us" ? "US equities" : k === "india" ? "India equities" : k);
export const formatTs = (ts: string) => {
  const n = Number(ts);
  return Number.isFinite(n) && n > 1e9 ? new Date(n * 1000).toLocaleString() : ts; // backend sends unix seconds as a string
};

export type AsyncState<T> = { status: "idle" | "loading" | "ok" | "error"; data?: T; error?: string };
export function useAsync<T>() {
  const [s, set] = useState<AsyncState<T>>({ status: "idle" });
  const run = useCallback(async (fn: () => Promise<T>) => {
    set({ status: "loading" });
    try { set({ status: "ok", data: await fn() }); }
    catch (e) { set({ status: "error", error: e instanceof Error ? e.message : String(e) }); }
  }, []);
  return { ...s, run };
}
