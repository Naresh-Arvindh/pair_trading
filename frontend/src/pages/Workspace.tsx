import { useEffect, useState } from "react";
import { api } from "../services/api";
import { demoPair } from "../fixtures";
import { useApp } from "../store";
import { actionLabel, latencyLabel, num, useAsync } from "../lib";
import RelativeChart from "../components/Chart";
import { Banner, Btn, Card, Empty, Footer, Metric, PageHeader } from "../components/ui";
import type { PairResult } from "../types";

export default function Workspace() {
  const { mode, market, universes, conn, connError, retry } = useApp();

  const [pairId, setPairId] = useState("");
  const [view, setView] = useState<"indexed" | "raw">("indexed");

  const ev = useAsync<PairResult>();

  // The global market toggle determines which pairs are displayed.
  const list = universes?.[market] ?? [];

  useEffect(() => {
    if (list.length && !list.some((p) => p.id === pairId)) {
      setPairId(list[0].id);
    }
  }, [list, pairId]);

  const selected = list.find((p) => p.id === pairId);
  const d = ev.data;
  const s = d?.signal;
  const fallback = d?.verdict.is_fallback ?? d?.verdict.fallback ?? d?.verdict.used_fallback;

  const evaluate = () =>
    ev.run(() =>
      mode === "demo"
        ? Promise.resolve(demoPair(pairId))
        : api.pair(market, pairId)
    );

  return (
    <>
      <PageHeader title="Pair workspace" desc="" />

      <Card>
        <div className="toolbar">
          <label>
            Pair
            <select
              value={pairId}
              onChange={(e) => setPairId(e.target.value)}
              disabled={!list.length}
            >
              {!list.length && <option value="">No pairs loaded</option>}
              {list.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.ticker_a} / {p.ticker_b}
                </option>
              ))}
            </select>
          </label>

          <span className="muted sm grow">
            {selected ? `${selected.name_a} / ${selected.name_b}` : ""}
          </span>

          <Btn
            onClick={evaluate}
            busy={ev.status === "loading"}
            disabled={
              !pairId || (mode === "engine" && conn !== "connected")
            }
          >
            Evaluate pair →
          </Btn>
        </div>
      </Card>

      {mode === "engine" && conn === "connecting" && (
        <Banner kind="info">Connecting to engine…</Banner>
      )}

      {mode === "engine" && conn === "unavailable" && (
        <Banner onRetry={retry}>{connError}</Banner>
      )}

      {ev.status === "error" && (
        <Banner onRetry={evaluate}>{ev.error}</Banner>
      )}

      {d && d.pair.id !== pairId && (
        <Banner kind="warn">
          The engine did not recognise "{pairId}" and evaluated {d.pair.id} instead.
        </Banner>
      )}

      <div className="grid4">
        <Metric label="Spread z-score" value={num(s?.z_score)} unit="σ" note="" />
        <Metric label="Signal action" value={s ? actionLabel(s.action) : "—"} note="" />
        <Metric label="Hedge ratio" value={num(s?.hedge_ratio, 3)} unit="β" note="" />
        <Metric
          label="Mean-reversion half-life"
          value={num(s?.half_life_bars, 1)}
          unit="bars"
          note=""
        />
      </div>

      <div className="split">
        <Card
          title="Relative performance"
          action={
            <div className="seg" role="group" aria-label="Chart view">
              <button
                className={view === "indexed" ? "on" : ""}
                onClick={() => setView("indexed")}
              >
                Indexed %
              </button>
              <button
                className={view === "raw" ? "on" : ""}
                onClick={() => setView("raw")}
              >
                Raw
              </button>
            </div>
          }
        >
          <p className="muted sm">{view === "indexed" ? "" : ""}</p>
          {d ? (
            <RelativeChart
              a={d.prices_a}
              b={d.prices_b}
              labelA={d.pair.ticker_a}
              labelB={d.pair.ticker_b}
              view={view}
            />
          ) : (
            <Empty> </Empty>
          )}
        </Card>

        <div className="stack">
          <Card title="Risk gate" tag={mode === "demo" ? "" : "RULES"}>
            {!d ? (
              <Empty> </Empty>
            ) : (
              <>
                <div className={`gate ${d.verdict.veto ? "veto" : "ok"}`}>
                  <strong>
                    {d.verdict.catalyst_type === "REVIEW" ? "REVIEW REQUIRED" : d.verdict.veto ? "TRADE VETOED" : "NO VETO"}
                  </strong>
                  <p>{d.verdict.reason}</p>
                </div>

                <dl className="kv">
                  <dt>Catalyst</dt>
                  <dd className="mono">{d.verdict.catalyst_type}</dd>

                  <dt>Risk evaluation</dt>
                  <dd className="mono">
                    {latencyLabel(d.verdict.latency_ms)}
                  </dd>

                  {fallback !== undefined && (
                    <>
                      <dt>Fallback</dt>
                      <dd className="mono">{fallback ? "Yes" : "No"}</dd>
                    </>
                  )}
                </dl>
              </>
            )}
          </Card>

          <Card
            title="Catalyst headlines"
            tag={String(d?.articles.length ?? 0).padStart(2, "0")}
          >
            {d?.articles.length ? (
              <ul className="heads">
                {d.articles.map((a, i) => (
                  <li key={i}>
                    {a.url && a.url !== "#" ? (
                      <a href={a.url} target="_blank" rel="noreferrer">
                        {a.title}
                      </a>
                    ) : (
                      a.title
                    )}
                  </li>
                ))}
              </ul>
            ) : (
              <Empty>{d ? "" : ""}</Empty>
            )}
          </Card>
        </div>
      </div>

      <Footer />
    </>
  );
}
