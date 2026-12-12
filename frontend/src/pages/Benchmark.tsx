import { api } from "../services/api";
import { demoBenchmark } from "../fixtures";
import { useApp } from "../store";
import { useAsync } from "../lib";
import { Banner, Btn, Card, Empty, Footer, PageHeader } from "../components/ui";
import type { Benchmark as B } from "../types";

export default function Benchmark() {
  const { mode } = useApp();
  const b = useAsync<B>();
  const run = () => b.run(async () => (mode === "demo" ? demoBenchmark() : api.benchmark()));
  const m = b.data?.metrics;
  return (
    <>
      <PageHeader title="Catalyst benchmark" desc="" />
      {b.status === "error" && <Banner onRetry={run}>{b.error}</Banner>}
      <Card title="Historical event evaluation" action={<Btn onClick={run} busy={b.status === "loading"}>Run benchmark</Btn>}>
        {b.status === "loading" && <Banner kind="info">Running the classifier on each documented event. The first inference may require a model download.</Banner>}
        {!b.data ? <Empty> </Empty> : (
          <>
            <div className="grid3">
              <div className="mini"><span className="muted sm">Structural-shock recall</span><b className="mono">{m?.structural_shock_recall}</b></div>
              <div className="mini"><span className="muted sm">Routine-noise specificity</span><b className="mono">{m?.routine_noise_specificity}</b></div>
              <div className="mini"><span className="muted sm">Overall accuracy</span><b className="mono">{m?.overall_accuracy}</b></div>
            </div>
            <div className="scroll"><table>
              <thead><tr><th>Pair</th><th>Type</th><th>Expected veto</th><th>Engine veto</th><th>Result</th><th>Documented move</th><th>Latency</th></tr></thead>
              <tbody>{b.data.cases.map((c) => (
                <tr key={c.pair} title={c.headline}><td>{c.pair}</td><td>{c.type}</td><td>{String(c.expected_veto)}</td><td>{String(c.slm_veto)}</td>
                  <td className={c.result === "PASS" ? "pass" : "miss"}>{c.result}</td><td className="mono">{c.documented_move}</td><td className="mono">{c.latency_ms ?? "—"} ms</td></tr>
              ))}</tbody>
            </table></div>
            <p className="muted sm">{m?.disclosure}</p>
          </>)}
      </Card>
      <Footer />
    </>
  );
}
