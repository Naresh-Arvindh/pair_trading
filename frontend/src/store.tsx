
import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import { api } from "./services/api";
import { demoUniverses } from "./fixtures";
import type { Universes } from "./types";

export type Mode = "demo" | "engine";
export type Market = "us" | "india";
export type Conn = "idle" | "connecting" | "connected" | "unavailable";

interface Ctx {
  mode: Mode;
  setMode: (m: Mode) => void;
  market: Market;
  setMarket: (m: Market) => void;
  conn: Conn;
  connError: string | null;
  universes: Universes | null;
  retry: () => void;
}

const AppCtx = createContext<Ctx | null>(null);

export const useApp = () => {
  const c = useContext(AppCtx);
  if (!c) throw new Error("AppProvider missing");
  return c;
};

export function AppProvider({ children }: { children: ReactNode }) {
  const [mode, setMode] = useState<Mode>("engine");
  const [market, setMarket] = useState<Market>("us");
  const [conn, setConn] = useState<Conn>("idle");
  const [connError, setErr] = useState<string | null>(null);
  const [engineUniverses, setEU] = useState<Universes | null>(null);
  const [tick, setTick] = useState(0);

  const retry = useCallback(() => setTick((t) => t + 1), []);

  useEffect(() => {
    if (mode !== "engine") {
      setConn("idle");
      return;
    }

    let alive = true;
    setConn("connecting");
    setErr(null);

    api.universes()
      .then((u) => {
        if (alive) {
          setEU(u);
          setConn("connected");
        }
      })
      .catch((e: Error) => {
        if (alive) {
          setConn("unavailable");
          setErr(e.message);
        }
      });

    return () => {
      alive = false;
    };
  }, [mode, tick]);

  const universes = mode === "demo" ? demoUniverses : engineUniverses;

  return (
    <AppCtx.Provider
      value={{
        mode,
        setMode,
        market,
        setMarket,
        conn,
        connError,
        universes,
        retry,
      }}
    >
      {children}
    </AppCtx.Provider>
  );
}
