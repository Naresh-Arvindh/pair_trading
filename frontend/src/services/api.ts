import type { Benchmark, CandidatePairs, ChatResult, ExploreRow, LabeledRiskCase, PairBenchmark, PairResult, RiskBenchmark, Trace, Universes } from "../types";

export const API_BASE: string = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:8080";

async function request<T>(path: string, init?: RequestInit, timeoutMs = 120_000): Promise<T> {
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    const res = await fetch(API_BASE + path, { ...init, signal: ctrl.signal });
    // The server always answers 200, even for unknown routes, so also check the body.
    if (!res.ok) throw new Error(`Engine returned HTTP ${res.status}.`);
    const json: unknown = await res.json();
    if (json && typeof json === "object" && "error" in json) {
      throw new Error(`Engine error: ${String((json as { error: unknown }).error)}`);
    }
    return json as T;
  } catch (e) {
    if (e instanceof DOMException && e.name === "AbortError") throw new Error("Request timed out.");
    if (e instanceof TypeError) throw new Error(`Engine unreachable at ${API_BASE}. Start it with "cargo run -- --api".`);
    throw e;
  } finally {
    clearTimeout(timer);
  }
}

const q = (o: Record<string, string>) => new URLSearchParams(o).toString();

export const api = {
  universes: () => request<Universes>("/api/universes", undefined, 15_000),
  pair: (universe: string, pair: string) => request<PairResult>(`/api/pair?${q({ universe, pair })}`),
  explore: async (universe: string) => (await request<{ explore: ExploreRow[] }>(`/api/explore?${q({ universe })}`)).explore,
  alerts: async () => (await request<{ alerts: Trace[] }>("/api/alerts", undefined, 15_000)).alerts,
  benchmark: () => request<Benchmark>("/api/benchmark"),
  benchmarkCandidates: (market: string) => request<CandidatePairs>(`/api/v1/benchmark/candidates?${q({ market })}`, undefined, 15_000),
  pairBenchmark: (market: string, lookback = 60, cost_bps_per_leg = 5) =>
    request<PairBenchmark>("/api/v1/benchmark/pairs", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ market, lookback, cost_bps_per_leg }) }, 180_000),
  riskBenchmark: (cases: LabeledRiskCase[]) =>
    request<RiskBenchmark>("/api/v1/benchmark/risk", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ cases }) }, 30_000),
  chat: (prompt: string) =>
    request<ChatResult>("/api/chat", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ prompt }) }),
};
