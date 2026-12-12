import { NavLink, Outlet } from "react-router-dom";
import { useApp } from "../store";

const links = [["workspace", "Workspace"], ["explore", "Explore"], ["history", "History"], ["benchmark", "Benchmark"], ["analyst", "Analyst"]];

export default function Shell() {
  const { mode, setMode, conn } = useApp();
  const status = mode === "demo" ? null : conn === "connecting" ? "Connecting to engine…" : conn === "connected" ? "" : conn === "unavailable" ? "Engine unavailable" : null;
  return (
    <>
      <nav className="topnav">
        <div className="nav-in">
          <div className="brand"><span className="logo" aria-hidden>⌁</span><div><strong>Pair Engine</strong><small className="mono muted">RESEARCH TERMINAL</small></div></div>
          <div className="links">{links.map(([p, l]) => <NavLink key={p} to={`/${p}`}>{l}</NavLink>)}</div>
          <div className="modes" role="group" aria-label="Data mode">
            <button className={mode === "demo" ? "on demo" : ""} aria-pressed={mode === "demo"} onClick={() => setMode("demo")}>Demo</button>
            <button className={mode === "engine" ? "on" : ""} aria-pressed={mode === "engine"} onClick={() => setMode("engine")}>Engine</button>
          </div>
        </div>
      </nav>
      {status && <div className={`status ${conn}`} role="status">{status}</div>}
      <main className="wrap">
        <Outlet key={mode} />
      </main>
    </>
  );
}
