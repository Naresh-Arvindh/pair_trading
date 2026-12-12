import { useState } from "react";
import { api } from "../services/api";
import { useApp } from "../store";
import { num, useAsync } from "../lib";
import { Banner, Btn, Card, Empty, Footer, PageHeader } from "../components/ui";
import type { Benchmark as SmokeBenchmark, CandidatePairs, LabeledRiskCase, PairBenchmark, RiskBenchmark } from "../types";

const exampleLabels = `[
  {"id":"example-1","pair":"PEP-KO","headline":"Replace this text with a real headline","expected":"REVIEW"}
]`;
const pct = (x: number | null | undefined) => x == null ? "—" : `${num(x, 2)}%`;
const percent = (x: number | null | undefined) => x == null ? "—" : `${num(x * 100, 1)}%`;

export default function Benchmark() {
  const { market, mode, conn } = useApp();
  const pairRun = useAsync<PairBenchmark>();
  const candidates = useAsync<CandidatePairs>();
  const riskRun = useAsync<RiskBenchmark>();
  const smoke = useAsync<SmokeBenchmark>();
  const [labelsJson, setLabelsJson] = useState("");
  const [labelError, setLabelError] = useState("");
  const connected = mode === "engine" && conn === "connected";
  const riskData = riskRun.data;

  const runPairs = () => pairRun.run(() => api.pairBenchmark(market));
  const loadCandidates = () => candidates.run(() => api.benchmarkCandidates(market));
  const runRisk = () => {
    setLabelError("");
    try {
      const parsed: unknown = JSON.parse(labelsJson);
      if (!Array.isArray(parsed) || parsed.length === 0) throw new Error("Enter a non-empty JSON array of labeled cases.");
      riskRun.run(() => api.riskBenchmark(parsed as LabeledRiskCase[]));
    } catch (e) {
      setLabelError(e instanceof Error ? e.message : "Could not parse JSON.");
    }
  };

  return (
    <>
      <PageHeader title="Benchmark toolkit" desc="Historical pair strategy replay and labeled headline-risk evaluation." />
      {!connected && <Banner kind="warn">Switch the app to Engine mode and wait for the backend connection before running benchmarks.</Banner>}

      <Card title="100-pair walk-forward replay" action={<Btn onClick={runPairs} busy={pairRun.status === "loading"} disabled={!connected}>Run {market === "india" ? "India" : "US"} benchmark →</Btn>}>
        <p className="muted sm">Fetches up to two years of adjusted daily prices for the selected market, aligns dates, and replays all 100 candidate pairs. The first run may take up to a minute; upstream data can fail or rate-limit.</p>
        {pairRun.status === "loading" && <Banner kind="info">Fetching price history and replaying the pair set. Keep this tab open; this request can take a while.</Banner>}
        {pairRun.status === "error" && <Banner onRetry={runPairs}>{pairRun.error}</Banner>}
        {pairRun.data && <>
          <div className="grid3">
            <div className="mini"><span className="muted sm">Pairs with usable history</span><b>{pairRun.data.summary.pairs_with_metrics} / {pairRun.data.candidate_count ?? pairRun.data.pairs_requested}</b></div>
            <div className="mini"><span className="muted sm">Mean / median return</span><b>{pct(pairRun.data.summary.mean_cumulative_return_pct)} / {pct(pairRun.data.summary.median_cumulative_return_pct)}</b></div>
            <div className="mini"><span className="muted sm">Positive after modeled costs</span><b>{pairRun.data.summary.pairs_profitable_after_modeled_costs} ({percent(pairRun.data.summary.profitable_pair_fraction)})</b></div>
          </div>
          <div className="benchmark-meta muted sm">Mean annualized Sharpe: <strong className="mono">{num(pairRun.data.summary.mean_annualized_sharpe)}</strong> · Lookback: {pairRun.data.lookback} bars · Cost: {pairRun.data.cost_bps_per_leg} bps per leg</div>
          <details className="benchmark-details"><summary>Show {pairRun.data.results.length} pair results</summary>
            <div className="scroll"><table><thead><tr><th>Pair</th><th>Group</th><th>Bars</th><th>Trades</th><th>Return</th><th>Sharpe</th><th>Max drawdown</th><th>Status</th></tr></thead>
              <tbody>{pairRun.data.results.map((r) => <tr key={`${r.index}-${r.pair}`}><td className="mono">{r.pair}</td><td>{r.sector_group ?? "—"}</td><td>{r.aligned_daily_bars ?? r.metrics?.bars ?? "—"}</td><td>{r.metrics?.trades ?? "—"}</td><td className="mono">{r.metrics ? pct(r.metrics.cumulative_return_pct) : "—"}</td><td className="mono">{r.metrics ? num(r.metrics.annualized_sharpe) : "—"}</td><td className="mono">{r.metrics ? pct(r.metrics.max_drawdown_pct) : "—"}</td><td>{r.error ? <span className="miss" title={r.error}>DATA UNAVAILABLE</span> : r.metrics?.status}</td></tr>)}</tbody>
            </table></div>
          </details>
          <p className="muted sm">{pairRun.data.disclosure}</p>
        </>}
        {!pairRun.data && pairRun.status !== "loading" && <Empty>Run the replay to see per-pair historical results.</Empty>}
      </Card>

      <Card title="Candidate pair catalog" action={<Btn className="ghost" onClick={loadCandidates} busy={candidates.status === "loading"} disabled={!connected}>Load candidates</Btn>}>
        {candidates.status === "error" && <Banner onRetry={loadCandidates}>{candidates.error}</Banner>}
        {candidates.data ? <>
          <p className="muted sm">{candidates.data.candidate_count} screening candidates across {candidates.data.groups.length} groups.</p>
          <details className="benchmark-details"><summary>Inspect candidate tickers</summary><div className="scroll"><table><thead><tr><th>Group</th><th>Pair</th><th>Security A</th><th>Security B</th></tr></thead><tbody>{candidates.data.candidates.map((p) => <tr key={p.id}><td>{p.sector_group}</td><td className="mono">{p.id}</td><td>{p.name_a} <span className="muted">({p.ticker_a})</span></td><td>{p.name_b} <span className="muted">({p.ticker_b})</span></td></tr>)}</tbody></table></div></details>
          <p className="muted sm">{candidates.data.disclosure}</p>
        </> : <p className="muted sm">Candidate pairs are sector-grouped screening inputs. Similar sector membership does not mean two stocks are cointegrated.</p>}
      </Card>

      <Card title="Headline risk benchmark" tag="INDEPENDENT LABELS REQUIRED">
        <p className="muted sm">Paste your independently labeled cases as JSON. The engine compares its rule verdict with your expected label; it does not invent ground truth. Use CLEAR, VETO, or REVIEW.</p>
        <label className="benchmark-label">Labeled cases (JSON array)<textarea className="benchmark-json" rows={7} spellCheck={false} value={labelsJson} onChange={(e) => setLabelsJson(e.target.value)} placeholder={exampleLabels} /></label>
        {labelError && <Banner>{labelError}</Banner>}
        <div className="toolbar"><Btn onClick={runRisk} busy={riskRun.status === "loading"} disabled={!connected || !labelsJson.trim()}>Evaluate labeled set →</Btn></div>
        {riskRun.status === "error" && <Banner onRetry={runRisk}>{riskRun.error}</Banner>}
        {riskData && <>
          <div className="grid3"><div className="mini"><span className="muted sm">Labeled cases</span><b>{riskData.sample_count}</b></div><div className="mini"><span className="muted sm">Agreement accuracy</span><b>{percent(riskData.accuracy)}</b></div><div className="mini"><span className="muted sm">Correct labels</span><b>{riskData.cases.filter((c) => c.correct).length} / {riskData.sample_count}</b></div></div>
          <div className="scroll"><table><thead><tr><th>Expected ↓ / predicted →</th>{riskData.confusion_matrix.labels.map((label) => <th key={label}>{label}</th>)}</tr></thead><tbody>{riskData.confusion_matrix.labels.map((label, i) => <tr key={label}><td>{label}</td>{riskData.confusion_matrix.rows_expected_columns_predicted[i].map((n, j) => <td className="mono" key={`${label}-${j}`}>{n}</td>)}</tr>)}</tbody></table></div>
          <h3 className="benchmark-subhead">Per-label metrics</h3><div className="scroll"><table><thead><tr><th>Label</th><th>Precision</th><th>Recall</th><th>F1</th><th>Support</th></tr></thead><tbody>{riskData.per_class.map((c) => <tr key={c.label}><td>{c.label}</td><td>{percent(c.precision)}</td><td>{percent(c.recall)}</td><td>{percent(c.f1)}</td><td>{c.support}</td></tr>)}</tbody></table></div>
          <p className="muted sm">{riskData.disclosure}</p>
        </>}
      </Card>

      <details className="benchmark-legacy"><summary>Legacy handwritten smoke cases</summary>
        <Card title="Rules smoke test" action={<Btn className="ghost" onClick={() => smoke.run(api.benchmark)} busy={smoke.status === "loading"} disabled={!connected}>Run smoke check</Btn>}>
          {smoke.status === "error" && <Banner onRetry={() => smoke.run(api.benchmark)}>{smoke.error}</Banner>}
          {smoke.data ? <><div className="scroll"><table><thead><tr><th>Pair</th><th>Expected</th><th>Actual</th><th>Result</th><th>Risk time</th><th>Headline</th></tr></thead><tbody>{smoke.data.cases.map((c, i) => { const match = c.expected_smoke_outcome === c.actual; return <tr key={`${c.pair}-${i}`}><td>{c.pair}</td><td>{c.expected_smoke_outcome}</td><td>{c.actual}</td><td className={match ? "pass" : "miss"}>{match ? "MATCH" : "MISMATCH"}</td><td>{num(c.latency_ms)} ms</td><td>{c.headline}</td></tr>; })}</tbody></table></div><p className="muted sm">{smoke.data.disclosure}</p></> : <p className="muted sm">These four examples are behavior checks only, not an accuracy benchmark.</p>}
        </Card>
      </details>
      <Footer />
    </>
  );
}
