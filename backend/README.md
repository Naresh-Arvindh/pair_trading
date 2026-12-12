# Pair Engine backend

Small Rust HTTP backend for live pair research. Risk decisions use explainable
deterministic rules with a fail-closed REVIEW state; the backend has no Candle,
tokenizer, Llama, model download, or hosted inference dependency.

## Requirements

- Rust stable with edition 2024 support (Rust 1.85 or newer).
- Network access to Yahoo Finance chart data and Google News RSS for live pair
  requests. These are third-party public endpoints and can rate-limit or fail.
- No GPU or model files are required.

## Run

```sh
cargo run --release -- --api
```

The server binds to `127.0.0.1:8080`. Set `PAIR_ENGINE_BIND` to change the
address. Keep the default for local development. The API allows wildcard CORS
to preserve the supplied frontend integration; restrict this before exposing
the server to an untrusted network.

## Routes

- `GET /health` and `GET /ready`
- `GET /api/universes`
- `GET /api/pair?universe=us&pair=PEP-KO`
- `GET /api/explore?universe=india`
- `GET /api/alerts`
- `POST /api/chat` with `{"prompt":"..."}`
- `POST /api/slm-test` with `{"pair":"PEP-KO","headline":"..."}` (legacy
  route; now deterministic rules, not SLM)
- `GET /api/benchmark` (quick deterministic smoke cases, not accuracy metrics)
- `GET /openapi.json` (machine-readable API description)
- Versioned toolkit routes under `/api/v1/` for health, catalog, pair analysis,
  risk classification, and benchmarks

## Tools & Toolkits interface

The backend is usable as a standalone HTTP toolkit. It does not need a model
server, API key, or separate inference package. The versioned routes are:

- `GET /api/v1/pairs/catalog` — the small live UI universe
- `GET /api/v1/pairs/analyze?universe=us&pair=PEP-KO` — current pair analysis
- `POST /api/v1/risk/classify` — `{"pair":"PEP-KO","headline":"..."}`
- `GET /api/v1/benchmark/candidates?market=india` — 100 screening candidates
  for `us` or `india` (10 groups of five securities, all within-group pairs)
- `POST /api/v1/benchmark/pairs` — send `{"market":"us"}` to replay the
  100 candidate pairs against up to two years of aligned adjusted daily closes.
  Optional `lookback` defaults to 60 bars and `cost_bps_per_leg` to 5 bps.
  The endpoint uses at most eight concurrent upstream price requests. It can
  take time and Yahoo may rate-limit; unavailable candidates are reported per
  row rather than silently dropped.
- `POST /api/v1/benchmark/pairs` also accepts `{"pairs":[{"pair":"X-Y",
  "prices_a":[...],"prices_b":[...]}]}` for caller-supplied aligned history,
  up to 100 pairs.
- `POST /api/v1/benchmark/risk` accepts caller-labeled cases, e.g.
  `{"cases":[{"id":"1","pair":"PEP-KO","headline":"...",
  "expected":"CLEAR"}]}`. Allowed labels: `CLEAR`, `VETO`, `REVIEW`.
  Returns accuracy, confusion matrix, and per-label precision/recall/F1.

`examples/pair_engine_client.py` is a dependency-free Python SDK example.
The pair replay returns walk-forward strategy statistics, not “accuracy.” The
risk evaluator measures agreement with the labels provided by its caller. A
credible risk accuracy estimate requires a sizable, independently labeled,
held-out set; the included smoke cases are not that set. The 100 screening
pairs are candidates, not asserted cointegrated pairs. The historical endpoint
reports data failures and documents survivorship, transaction cost, and
execution limitations.

Pair analysis returns the previous `pair`, `prices_a`, `prices_b`, `signal`,
`verdict`, and `articles` fields plus timings, data freshness, decision source,
and news-feed errors. A market data failure returns HTTP 503; invalid statistics
return 422. No synthetic prices or headlines are substituted. Empty news,
partial news-source failure, stale market bars, and uncertain headlines block
new entries with REVIEW. Bars older than 15 minutes are marked non-current and
force REVIEW, including when the market is closed.

## Risk policy

- Explicit severe, company-specific events: VETO.
- Clearly routine, specifically identified commentary: CLEAR.
- Unknown or ambiguous pair-related headlines, missing/incomplete news, stale
  market data, or unverified relevance: REVIEW (entry blocked pending review).

The rules are conservative, maintainable triage logic. They are not a trained
language model, formal financial advice, proof of cointegration, or a measured
estimate of real-world classification accuracy. `/api/benchmark` is a set of
handwritten smoke cases and must not be described as a held-out benchmark.

Pair math uses an OLS hedge ratio and the spread z-score against prior bars in
the selected window. This alone does not establish cointegration or trading
profitability. Review the source and data assumptions before using signals.

## Validate

```sh
cargo fmt --check
cargo check --release
cargo test --release
cargo run --release -- --api
curl http://127.0.0.1:8080/health
curl http://127.0.0.1:8080/api/pair?universe=us\&pair=PEP-KO
```

The 7-second upstream HTTP timeout applies per request while price and news
lookups run concurrently. It is not a guaranteed 7-second end-to-end bound:
operating-system scheduling, DNS, external services, and request queuing still
affect response time. The API reports measured stage and total time.
