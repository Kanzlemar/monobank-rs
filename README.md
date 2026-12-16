# monobank-rs

🇬🇧 English · [🇺🇦 Українська](README.uk.md)

Unofficial async Rust SDK for every public [monobank](https://monobank.ua) API. Not
affiliated with or endorsed by monobank / Universal Bank.

> **Status: in development.** Nothing is published on crates.io yet. The design is in
> [ARCHITECTURE.md](ARCHITECTURE.md), the plan in [plans/roadmap.md](plans/roadmap.md).

## Coverage (planned for 0.1.0)

| API | Crate | Feature of `monobank` |
|---|---|---|
| Public: currency rates, bank key, jars | `monobank-personal` | `personal` (default) |
| Personal Open API (X-Token) + webhooks | `monobank-personal` | `personal` (default) |
| Open API for providers (corporate, ECDSA) + monoКЕП | `monobank-corporate` | `corporate` |
| corp-api for legal entities | `monobank-business` | `business` |
| Acquiring + webhooks | `monobank-acquiring` | `acquiring` |
| Покупка частинами (installments) | `monobank-installment` | `installment` |
| Open Banking (PSD2, mTLS) | `monobank-openbanking` | `openbanking` |

Beyond the endpoints: webhook signature verification with key rotation and
deduplication (framework-agnostic, ready `axum` handlers behind a feature), retries that
never repeat a non-idempotent payment, rate limiting, statement streams over long
periods, typed `Money`, ISO 4217 currencies and MCC categories.

## Design in short

- Async on tokio, HTTP by `reqwest` with rustls.
- One crate per API plus the `monobank` facade with features: depend on what you use.
- One `Error` type; unknown statuses and new fields from the bank never fail decoding.
- No panics in library code, no `unsafe`, no tokens or personal data in logs.
- Observability through `tracing` spans (OpenTelemetry via `tracing-opentelemetry`).

## Relation to go-monobank-sdk

A Rust rewrite of [go-monobank-sdk](https://github.com/OlexiyOdarchuk/go-monobank-sdk) by
the same author: the Go SDK's knowledge of how the APIs really behave, in idiomatic Rust.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) (and [AGENTS.md](AGENTS.md) if you work with an AI
agent). Issues labelled `good first issue` are a good start.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option. Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in this project by you, as defined in
the Apache-2.0 license, shall be dual licensed as above, without any additional terms or
conditions.
