// Shapes below are inferred from backend/src/api_server.rs (the serialized
// structs themselves live in universes.rs / pair_math.rs / slm_veto.rs).
export interface PairConfig { id: string; ticker_a: string; ticker_b: string; name_a: string; name_b: string }
export type Universes = Record<string, PairConfig[]>;
export interface Signal { latest_ratio: number; mean: number; std_dev: number; z_score: number; action: string; hedge_ratio: number; half_life_bars: number }
export interface Verdict { veto: boolean; catalyst_type: string; reason: string; latency_ms?: number; fallback?: boolean; used_fallback?: boolean }
export interface Article { title: string; url: string }
export interface PairResult { pair: PairConfig; prices_a: number[]; prices_b: number[]; signal: Signal; verdict: Verdict; articles: Article[] }
export interface ExploreRow { pair: PairConfig; signal: Signal; articles: Article[] }
export interface Trace { timestamp: string; pair: string; z_score: number; steps_executed: number; verdict: Verdict | null; skipped_duplicate: boolean }
export interface BenchCase { pair: string; type: string; expected_veto: boolean; slm_veto: boolean; result: string; documented_move: string; headline: string; latency_ms?: number }
export interface Benchmark { title: string; cases: BenchCase[]; metrics: { structural_shock_recall: string; routine_noise_specificity: string; overall_accuracy: string; disclosure: string } }
export interface ChatResult { response: string; verdict: Verdict | null }
