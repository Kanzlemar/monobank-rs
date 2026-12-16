# monobank-rs

[🇬🇧 English](README.md) · 🇺🇦 Українська

Неофіційний async SDK на Rust для всіх публічних API [monobank](https://monobank.ua). Не
повʼязаний з monobank / Universal Bank і не схвалений ними.

> **Стан: у розробці.** На crates.io ще нічого не опубліковано. Задум описано в
> [ARCHITECTURE.md](ARCHITECTURE.md), план у [plans/roadmap.md](plans/roadmap.md).

## Що покриває (план на 0.1.0)

| API | Крейт | Feature крейту `monobank` |
|---|---|---|
| Публічне: курси валют, ключ банку, банки | `monobank-personal` | `personal` (типово) |
| Personal Open API (X-Token) + вебхуки | `monobank-personal` | `personal` (типово) |
| Open API для провайдерів (corporate, ECDSA) + monoКЕП | `monobank-corporate` | `corporate` |
| corp-api для юросіб | `monobank-business` | `business` |
| Еквайринг + вебхуки | `monobank-acquiring` | `acquiring` |
| Покупка частинами | `monobank-installment` | `installment` |
| Open Banking (PSD2, mTLS) | `monobank-openbanking` | `openbanking` |

Окрім самих методів: перевірка підпису вебхуків зі зміною ключа й дедуплікацією (без
привʼязки до фреймворку, готові обробники `axum` за feature), повтори, які ніколи не
повторюють неідемпотентний платіж, обмеження частоти, потоки виписок за довгий період,
типізовані `Money`, валюти ISO 4217 і категорії MCC.

## Коротко про устрій

- Async на tokio, HTTP через `reqwest` з rustls.
- Окремий крейт на кожне API плюс фасад `monobank` з features: берете лише потрібне.
- Один тип `Error`; нові статуси й поля від банку ніколи не ламають розбір.
- Жодних panic у коді бібліотеки, жодного `unsafe`, жодних токенів чи персональних даних
  у логах.
- Спостережуваність через спани `tracing` (OpenTelemetry через `tracing-opentelemetry`).

## Звʼязок із go-monobank-sdk

Переписаний на Rust [go-monobank-sdk](https://github.com/OlexiyOdarchuk/go-monobank-sdk)
того ж автора: знання Go-версії про те, як API поводяться насправді, в ідіоматичному Rust.

## Як долучитися

Прочитайте [CONTRIBUTING.md](CONTRIBUTING.md) (і [AGENTS.md](AGENTS.md), якщо працюєте з
ШІ-агентом). Issue з міткою `good first issue` добре підходять для початку.

## Ліцензія

На ваш вибір [Apache License, Version 2.0](LICENSE-APACHE) або [MIT](LICENSE-MIT). Якщо
ви явно не вказали інше, кожен внесок, свідомо надісланий для включення в проєкт, як
визначено в Apache-2.0, ліцензується так само подвійно, без додаткових умов.
