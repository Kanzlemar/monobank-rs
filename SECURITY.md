# Security

This SDK handles bank tokens, signing keys and payment webhooks. Report a vulnerability
privately through [GitHub's private reporting](https://github.com/OlexiyOdarchuk/monobank-rs/security/advisories/new),
not in a public issue. You get an answer within a week.

In scope: anything in this repository that could leak a token or personal data, accept a
forged webhook or callback, repeat a payment, or send a credential over plain HTTP.

Out of scope: vulnerabilities of monobank's own services; report those to monobank.
