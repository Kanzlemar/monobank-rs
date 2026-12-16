# Roadmap to 0.1.0

The issues, in the order of work. Each is a GitHub issue (What and why / Design /
Acceptance criteria / Where to look / Dependencies). "Go:" names the files of
go-monobank-sdk v2.3.0 to learn from.

## Phase 0: repository (done on 2026-12-16)

Workspace with empty crates, lints, CI, LICENSE-MIT + LICENSE-APACHE, README (uk + en),
AGENTS.md, CONTRIBUTING.md, ARCHITECTURE.md, issue and PR templates, labels,
`specs/checksums.json` + `scripts/spec-drift.py` (specs themselves downloaded into the
git-ignored `specs/`).

## Phase 1: foundations (parallel)

- #2 **monobank-types: Currency, Money, Mcc**. ISO 4217 table with decimals,
   alpha-3 parsing; `Money` with checked arithmetic, `Display`, `parse_major`; MCC
   categories; optional serde. Property tests. Go: `money/`, `currency/`, `mcc/`.
- #3 **monobank-core: transport, errors, auth, retry, limiter**. `ApiRequest`,
   `Authorizer`, `Error`/`ApiError`, retry policy, `IntervalLimiter`, `Secret`,
   `string_enum!`, serde helpers (unix time, string-or-number), UUID v4,
   insecure-URL guard, tracing spans. Go: `client.go`, `retry.go`, `ratelimit.go`,
   `options.go`, `useragent.go`.
- #4 **monobank-core: webhook building blocks** (after #3). `KeyCache`, `Deduper`,
   `MemoryDeduper`, body limit, `WebhookError`. Go: `webhook/handler.go`,
   `acquiring/dedup.go`, `acquiring/handler.go`.

## Phase 2: API crates (in parallel, after phase 1)

- #5 **monobank-personal: public endpoints and jars**. Rates + `convert`, server
   key; `jar` module with a token-free `JarClient` (long id, short link). Go: `bank/`,
   `jar/`.
- #6 **monobank-personal: personal API and statements stream**. Client info,
   webhook subscription, statement, range stream with pacing and 500-row re-anchoring.
   Go: `personal/`, `bank/data.go`, `bank/statement.go`.
- #7 **monobank-personal: webhook receiver** (after #4 and #6). secp256k1 verify,
   parse, `Receiver`, axum feature. Go: `webhook/`.
- #8 **monobank-corporate**. Signing, auth flow, registration, settings, monoКЕП,
   statements, the five `v261113` endpoints. Go: `auth/corporate.go`, `corporate/`.
- #9 **monobank-business**. corp-api, idempotency keys, paginators, the two new
   endpoints, field check against the current spec. Go: `business/`.
- #10 **monobank-acquiring: endpoints**. All `/api/merchant/*`, typed errors. Go:
   `acquiring/` except webhook/lifecycle/reconcile/basket.
- #11 **monobank-acquiring: webhooks and helpers** (after #4 and #10). P-256 verify,
    receiver, freshness, `poll_invoice`, basket, reconciliation, subscription health.
    Go: `acquiring/webhook.go`, `handler.go`, `lifecycle.go`, `reconcile.go`,
    `basket.go`, `subscription.go`.
- #12 **monobank-installment**. HMAC signing, decimal money, orders, QR cart,
    guarantee letters, reports, callback verification. Go: `installment/`.
- #13 **monobank-openbanking**. mTLS, consents, accounts, payments, test
    certificates, header data in responses. Go: `openbanking/`.

## Phase 3: finishing

- #14 **monobank-testkit**. Mock helpers over wiremock, webhook signers for
    personal/acquiring/installment, JSON builders. Go: `monobanktest/`.
- #15 **monobank facade, guides, examples, llms.txt**. Features, re-exports, `monobank::guide::*` modules, one example
    per API, `llms.txt`, README quick start.
- #16 **Release 0.1.0**. crates.io publishing order, CHANGELOG, tags. Needs the
    maintainer's crates.io token and approval.

## Later (open for votes and pull requests)

- #17 Blocking API (`feedback wanted`).
- #18 actix-web webhook handlers (`feedback wanted`).
- #19 Fuzz targets for webhook and callback parsing.
- #20 `cargo semver-checks` in CI after 0.1.0.
