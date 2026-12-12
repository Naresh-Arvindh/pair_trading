// DEMO ONLY. Everything here is simulated for interface demonstration and is
// never used in Engine mode.
import type { Benchmark, ChatResult, ExploreRow, PairConfig, PairResult, Trace, Universes } from "./types";

const nvda: PairConfig = { id: "NVDA-AMD", ticker_a: "NVDA", ticker_b: "AMD", name_a: "NVIDIA", name_b: "AMD" };
const pep: PairConfig = { id: "PEP-KO", ticker_a: "PEP", ticker_b: "KO", name_a: "PepsiCo", name_b: "Coca-Cola" };
const hdfc: PairConfig = { id: "HDFCBANK.NS-ICICIBANK.NS", ticker_a: "HDFCBANK.NS", ticker_b: "ICICIBANK.NS", name_a: "HDFC Bank", name_b: "ICICI Bank" };
export const demoUniverses: Universes = { us: [nvda, pep], india: [hdfc] };

const series = (base: number, amp: number, phase: number, drift: number) =>
  Array.from({ length: 30 }, (_, i) => +(base * (1 + drift * i + amp * Math.sin(i / 3 + phase))).toFixed(2));
const signal = (z: number, action: string, hedge: number, hl: number) => ({ latest_ratio: 1.0, mean: 1.0, std_dev: 0.05, z_score: z, action, hedge_ratio: hedge, half_life_bars: hl });

export function demoPair(id: string): PairResult {
  const pair = [nvda, pep, hdfc].find((p) => p.id === id) ?? nvda;
  return {
    pair, prices_a: series(120, 0.012, 0, -0.0007), prices_b: series(140, 0.01, 1.5, 0.0003),
    signal: signal(-2.04, "LONG_A_SHORT_B", -0.193, 7.3),
    verdict: { veto: false, catalyst_type: "NOISE", reason: "Illustrative sector commentary shows no company-specific structural catalyst.", latency_ms: 214 },
    articles: [{ title: `[${pair.ticker_a}] Simulated headline: shares drift as investors look ahead to quarterly results`, url: "#" }],
  };
}
export const demoExplore = (): ExploreRow[] => [
  { pair: nvda, signal: signal(-2.04, "LONG_A_SHORT_B", -0.193, 7.3), articles: [] },
  { pair: pep, signal: signal(1.31, "HOLD", 0.84, 9.1), articles: [] },
  { pair: hdfc, signal: signal(0.42, "HOLD", 0.97, 11.6), articles: [] },
];
export const demoTraces = (): Trace[] => [
  { timestamp: "1765550689", pair: "NVDA-AMD", z_score: -2.04, steps_executed: 4, verdict: demoPair("NVDA-AMD").verdict, skipped_duplicate: false },
];
export const demoBenchmark = (): Benchmark => ({
  title: "Simulated 10-case classification evaluation",
  cases: [
    ["ACME-BETA", "SHOCK", true, true, "-18% (simulated)", "Regulator suspends flagship product line"],
    ["GAMMA-DELT", "SHOCK", true, true, "-22% (simulated)", "Company discloses accounting restatement"],
    ["PEP-KO", "NOISE", false, false, "-0.8% (simulated)", "Analyst trims price target on currency headwinds"],
    ["JPM-BAC", "NOISE", false, false, "+0.4% (simulated)", "Routine dividend update announced"],
  ].map(([pair, type, e, s, mv, h]) => ({ pair: pair as string, type: type as string, expected_veto: e as boolean, slm_veto: s as boolean, result: "PASS", documented_move: mv as string, headline: h as string, latency_ms: 180 })),
  metrics: { structural_shock_recall: "2/2 caught", routine_noise_specificity: "2/2 ignored", overall_accuracy: "4/4", disclosure: "Simulated illustration only. Not real benchmark output." },
});
export const demoChat = (prompt: string): ChatResult =>
  prompt.startsWith("simulate:")
    ? { response: `Simulated what-if for "${prompt.slice(9).trim()}": Veto: true, Catalyst Type: SHOCK. (Illustrative fixture, not an engine result.)`, verdict: { veto: true, catalyst_type: "SHOCK", reason: "Simulated structural catalyst.", latency_ms: 190 } }
    : { response: "Simulated explanation: NVDA-AMD z-score -2.04, no veto, catalyst type NOISE. (Illustrative fixture.)", verdict: demoPair("NVDA-AMD").verdict };
