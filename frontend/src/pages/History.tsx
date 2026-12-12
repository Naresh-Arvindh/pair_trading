import { api } from "../services/api";
import { demoTraces } from "../fixtures";
import { useApp } from "../store";
import { formatTs, num, useAsync } from "../lib";
import { Banner, Btn, Card, Empty, Footer, PageHeader } from "../components/ui";
import type { Trace } from "../types";

export default function History() {
  const { mode } = useApp();
  const h = useAsync<Trace[]>();
  const load = () => h.run(async () => (mode === "demo" ? demoTraces() : [...(await api.alerts())].reverse()));
  return (
    <>
      <PageHeader title="Evaluation history" desc="" />
      {h.status === "error" && <Banner onRetry={load}>{h.error}</Banner>}
      <Card title={mode === "demo" ? "Demo session traces" : "Recorded engine traces"}
        action={<Btn onClick={load} busy={h.status === "loading"}>Load history</Btn>}>
        {h.data === undefined ? <Empty>{mode === "demo" ? "" : ""}</Empty>
          : h.data.length === 0 ? <Empty>No traces recorded yet. Evaluate a pair in Workspace first.</Empty> : (
          <div className="scroll"><table>
            <thead><tr><th>Pair</th><th>Evaluated at</th><th>Z-score</th><th>Risk</th><th>Steps</th><th>Duplicate</th></tr></thead>
            <tbody>{h.data.map((t, i) => (
              <tr key={i}><td>{t.pair}</td><td className="mono" title={`raw: ${t.timestamp}`}>{formatTs(t.timestamp)}</td><td className="mono">{num(t.z_score)}</td>
                <td>{t.verdict ? (t.verdict.veto ? "Veto" : "No veto") : "—"}</td><td className="mono">{t.steps_executed}</td><td>{t.skipped_duplicate ? "Yes" : "No"}</td></tr>
            ))}</tbody>
          </table></div>)}
      </Card>
      <Footer />
    </>
  );
}
