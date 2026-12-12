// Shapes below are inferred from backend/src/api_server.rs (the serialized
// structs themselves live in the Rust backend source modules.
export interface PairConfig { id: string; ticker_a: string; ticker_b: string; name_a: string; name_b: string }
export type Universes = Record<string, PairConfig[]>;
export interface Signal { latest_ratio: number; mean: number; std_dev: number; z_score: number; action: string; hedge_ratio: number; half_life_bars: number }
export interface Verdict { veto: boolean; catalyst_type: string; reason: string; latency_ms?: number; decision_status?: string; decision_source?: string; review_required?: boolean; is_fallback?: boolean; fallback?: boolean; used_fallback?: boolean; matched_rule?: string | null }
export interface Article { title: string; url: string }
export interface PairResult { pair: PairConfig; prices_a: number[]; prices_b: number[]; signal: Signal; verdict: Verdict; articles: Article[] }
export interface ExploreRow { pair: PairConfig; signal: Signal; articles: Article[] }
export interface Trace { timestamp: string; pair: string; z_score: number; steps_executed: number; verdict: Verdict | null; skipped_duplicate: boolean }
export interface BenchCase { pair: string; headline: string; expected_smoke_outcome: "VETO" | "CLEAR" | "REVIEW"; actual: "VETO" | "CLEAR" | "REVIEW"; decision_source: string; reason: string; latency_ms: number }
export interface Benchmark { mode: string; cases: BenchCase[]; disclosure: string }
export type RiskLabel = "CLEAR" | "VETO" | "REVIEW";
export interface LabeledRiskCase { id?: string | number; pair?: string; headline: string; expected: RiskLabel }
export interface RiskBenchmark { mode: string; sample_count: number; accuracy: number; confusion_matrix: { labels: RiskLabel[]; rows_expected_columns_predicted: number[][] }; per_class: { label: RiskLabel; precision: number | null; recall: number | null; f1: number | null; support: number }[]; cases: { id: string | number; pair: string; expected: RiskLabel; predicted: RiskLabel; correct: boolean; reason: string; latency_ms: number }[]; disclosure: string }
export interface PairBenchmarkMetrics { bars: number; out_of_sample_bars: number; trades: number; win_rate: number | null; cumulative_return_pct: number; annualized_sharpe: number | null; max_drawdown_pct: number; transaction_cost_bps_per_leg: number; lookback: number; status: string }
export interface PairBenchmark { mode: string; market?: string; candidate_count?: number; pairs_requested?: number; pairs_with_metrics?: number; lookback: number; cost_bps_per_leg: number; price_source?: string; summary: { pairs_with_metrics: number; pairs_profitable_after_modeled_costs: number; profitable_pair_fraction: number | null; mean_cumulative_return_pct: number | null; median_cumulative_return_pct: number | null; mean_annualized_sharpe: number | null }; results: { index: number; pair: string; sector_group?: string; aligned_daily_bars?: number; metrics?: PairBenchmarkMetrics; error?: string }[]; disclosure: string }
export interface CandidatePair { id: string; market: string; sector_group: string; ticker_a: string; name_a: string; ticker_b: string; name_b: string }
export interface CandidatePairs { market: string; candidate_count: number; candidates: CandidatePair[]; groups: { sector_group: string; pair_count: number }[]; disclosure: string }
export interface ChatResult { response: string; verdict: Verdict | null }
