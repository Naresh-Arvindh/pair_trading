# Edge Pair – research terminal frontend

React + Vite + TypeScript UI for the `pair_engine` Rust backend. **Research only – no order execution.**

## Run
```bash
# backend (from backend/): binds 127.0.0.1:8080
cargo run -- --api        # `--serve` is equivalent

# frontend
cd frontend
cp .env.example .env      # optional; defaults to http://127.0.0.1:8080
npm install
npm run dev
```
Scripts: `npm run typecheck`, `npm run build`. No test or lint scripts are configured.

## Structure
`src/services/api.ts` typed client · `src/types.ts` DTOs · `src/fixtures.ts` Demo-only data · `src/store.tsx` mode + engine connection · `src/pages/*` the five routes (`/workspace /explore /history /benchmark /analyst`) · `src/components/*` shell, shared UI, SVG chart.

## Demo vs Engine
- **Demo**: fixtures from `fixtures.ts`, labelled "DEMO · SIMULATED DATA". No backend needed.
- **Engine**: real responses only. Switching modes remounts the page, so the two never mix. Failures show an error with Retry; nothing falls back to Demo.

## API integration map (from `api_server.rs`)
Host `127.0.0.1:8080`. CORS: `Access-Control-Allow-Origin: *`, methods GET/POST/OPTIONS, header Content-Type, so no dev proxy is needed.

| Route | Used by | Response |
|---|---|---|
| `GET /api/universes` | selectors, connection check | `{us:[PairConfig], india:[PairConfig]}` |
| `GET /api/pair?universe=&pair=` | Workspace | `{pair, prices_a, prices_b, signal, verdict, articles}` |
| `GET /api/explore?universe=` | Explore | `{explore:[{pair, signal, articles}]}` sorted by abs z-score; no risk gate |
| `GET /api/alerts` | History | `{alerts:[{timestamp, pair, z_score, steps_executed, verdict, skipped_duplicate, google_search_url}]}` |
| `GET /api/benchmark` | Benchmark | `{title, cases[], metrics{...}}` |
| `POST /api/chat` `{prompt}` | Analyst | `{response, verdict}`; prefix `simulate:` (or `headline:`) for what-if |

## Backend behaviours the UI works around
- Errors are not HTTP errors: unknown routes return **200** `{"error":"Not Found"}`. The client checks the body for `error`.
- `/api/pair` and `/api/explore` silently substitute hard-coded sample prices when Yahoo retrieval fails, with no flag in the response. Engine pages therefore say "source unverified".
- `/api/pair` falls back to the universe's first pair for an unknown id; the UI warns when ids differ.
- `/api/pair` has the side effect of saving agent state and appending a history trace. It always runs the risk gate (it never skips on HOLD), so `NO VETO` there means the gate really ran; before evaluation the card says `NOT EVALUATED`.
- `/api/chat` returns templated text, not a generated explanation. Simulations use placeholder signal values (only the z-score and pair come from agent state).
- `/api/alerts` timestamps are unix seconds as strings; the UI formats them and keeps the raw value in a tooltip.
- `/api/explore` and `/api/benchmark` are slow (network and model per pair/case). The server is single-threaded, so one slow request blocks others.
- The exact serialized fields of `PairConfig`, `PairSignal` and `Verdict` were inferred from `api_server.rs` usage; `universes.rs`, `pair_math.rs` and `slm_veto.rs` were not provided. `Verdict.fallback` is shown only if present.

## Not exposed by the backend
Entry threshold, hedge-ratio method and lookback (Figma shows "±2.00σ", "OLS · 20-bar"), a per-pair headline classification, and a way to choose pairs for chat simulations. These are omitted rather than invented.

## Known limitations
Plain CSS and a hand-rolled SVG chart are used instead of Tailwind/shadcn/TanStack Query/Zustand to keep dependencies minimal. No automated tests, and not yet exercised against a running backend.
