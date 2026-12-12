import { api } from "../services/api";
import { demoExplore } from "../fixtures";
import { useApp } from "../store";
import { actionLabel, num, universeLabel, useAsync } from "../lib";
import { Banner, Btn, Card, Empty, Footer, PageHeader } from "../components/ui";
import type { ExploreRow } from "../types";

export default function Explore() {
  const { mode, market, conn, connError, retry } = useApp();

  const sc = useAsync<ExploreRow[]>();

  const scan = () =>
    sc.run(async () => {
      const rows =
        mode === "demo"
          ? demoExplore()
          : await api.explore(market);

      return [...rows].sort(
        (x, y) =>
          Math.abs(y.signal.z_score) - Math.abs(x.signal.z_score)
      );
    });

  return (
    <>
      <PageHeader title="Universe explorer" desc="" />

      <Card>
        <div className="toolbar">
          <span className="muted sm">
            Selected market: <strong>{universeLabel(market)}</strong>
          </span>

          <span className="grow" />

          <Btn
            onClick={scan}
            busy={sc.status === "loading"}
            disabled={mode === "engine" && conn !== "connected"}
          >
            Scan universe →
          </Btn>
        </div>
      </Card>

      {mode === "engine" && conn === "connecting" && (
        <Banner kind="info">Connecting to engine…</Banner>
      )}

      {mode === "engine" && conn === "unavailable" && (
        <Banner onRetry={retry}>{connError}</Banner>
      )}

      {sc.status === "loading" && mode === "engine" && (
        <Banner kind="info">
          Scanning every pair in this universe. The engine fetches prices and
          headlines per pair, so this can take a while.
        </Banner>
      )}

      {sc.status === "error" && (
        <Banner onRetry={scan}>{sc.error}</Banner>
      )}

      <Card title={`${universeLabel(market)} · ranked signals`}>
        {sc.data ? (
          <div className="scroll">
            <table>
              <thead>
                <tr>
                  <th>#</th>
                  <th>Pair</th>
                  <th>Z-score</th>
                  <th>|Z|</th>
                  <th>Action</th>
                  <th>Hedge ratio</th>
                  <th>Half-life</th>
                </tr>
              </thead>

              <tbody>
                {sc.data.map((r, i) => (
                  <tr key={r.pair.id}>
                    <td>{i + 1}</td>
                    <td>{r.pair.id}</td>
                    <td className="mono">{num(r.signal.z_score)}</td>
                    <td className="mono">
                      {num(Math.abs(r.signal.z_score))}
                    </td>
                    <td>{actionLabel(r.signal.action)}</td>
                    <td className="mono">
                      {num(r.signal.hedge_ratio, 3)}
                    </td>
                    <td className="mono">
                      {num(r.signal.half_life_bars, 1)} bars
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <Empty> </Empty>
        )}
      </Card>

      <Footer />
    </>
  );
}