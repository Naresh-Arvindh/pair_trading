import { useState } from "react";
import { api } from "../services/api";
import { demoChat } from "../fixtures";
import { useApp } from "../store";
import { latencyLabel, useAsync } from "../lib";
import { Banner, Btn, Card, Footer, PageHeader } from "../components/ui";
import type { ChatResult } from "../types";

export default function Analyst() {
  const { mode, conn, connError, retry } = useApp();
  const [headline, setHeadline] = useState("");
  const [last, setLast] = useState<string>("");
  const r = useAsync<ChatResult>();
  const send = (prompt: string) => { setLast(prompt); return r.run(async () => (mode === "demo" ? demoChat(prompt) : api.chat(prompt))); };
  const blocked = mode === "engine" && conn !== "connected";
  const busy = r.status === "loading";
  return (
    <>
      <PageHeader title="Risk analyst" desc="" />
      {mode === "engine" && conn === "unavailable" && <Banner onRetry={retry}>{connError}</Banner>}
      {r.status === "error" && <Banner onRetry={() => send(last)}>{r.error}</Banner>}
      <Card title="Engine explanation & simulation" action={<Btn onClick={() => send("Explain the latest evaluation")} busy={busy} disabled={blocked}>Explain latest evaluation</Btn>}>
        <label className="field">
          <div className="row">
            <input value={headline} onChange={(e) => setHeadline(e.target.value)} placeholder="e.g. Company announces an unexpected production halt" />
            <Btn onClick={() => send(`simulate: ${headline.trim()}`)} busy={busy} disabled={blocked || !headline.trim()}>Simulate headline</Btn>
          </div>
        </label>
        <p className="muted sm"></p>
        {r.data && (
          <div className="result">
            <p className="sm muted">{mode === "demo" ? "Simulated response" : "Engine response (templated text, not a generated explanation)"}</p>
            <p>{r.data.response}</p>
            {r.data.verdict && (
              <dl className="kv"><dt>Veto</dt><dd className="mono">{String(r.data.verdict.veto)}</dd><dt>Catalyst</dt><dd className="mono">{r.data.verdict.catalyst_type}</dd>
                <dt>Reason</dt><dd>{r.data.verdict.reason}</dd><dt>Risk evaluation</dt><dd className="mono">{latencyLabel(r.data.verdict.latency_ms)}</dd></dl>)}
          </div>)}
      </Card>
      <Footer />
    </>
  );
}
