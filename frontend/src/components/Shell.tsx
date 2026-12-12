import { NavLink, Outlet } from "react-router-dom";
import { useApp } from "../store";

const links = [
  ["workspace", "Workspace"],
  ["explore", "Explore"],
  ["history", "History"],
  ["benchmark", "Benchmark"],
  ["analyst", "Analyst"],
];

export default function Shell() {
  const { market, setMarket, conn } = useApp();

  const status =
    conn === "connecting"
      ? "Connecting to engine…"
      : conn === "unavailable"
        ? "Engine unavailable"
        : null;

  return (
    <>
      <nav className="topnav">
        <div className="nav-in">
          <div className="brand">
            <span className="logo" aria-hidden>⌁</span>
            <div>
              <strong>Pair Engine</strong>
              
            </div>
          </div>

          <div className="links">
            {links.map(([p, l]) => (
              <NavLink key={p} to={`/${p}`}>
                {l}
              </NavLink>
            ))}
          </div>

          <div className="modes market-toggle" role="group" aria-label="Market">
            <button
              type="button"
              className={market === "us" ? "market-active" : ""}
              aria-pressed={market === "us"}
              onClick={() => setMarket("us")}
            >
              USA
            </button>

            <button
              type="button"
              className={market === "india" ? "market-active" : ""}
              aria-pressed={market === "india"}
              onClick={() => setMarket("india")}
            >
              India
            </button>
          </div>
        </div>
      </nav>

      {status && (
        <div className={`status ${conn}`} role="status">
          {status}
        </div>
      )}

      <main className="wrap">
        <Outlet key={market} />
      </main>
    </>
  );
}