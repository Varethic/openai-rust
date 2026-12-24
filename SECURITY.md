# Security

This is a new independent SDK, not a production readiness or full API parity claim.

- HTTPS uses reqwest with rustls and platform certificate verification. HTTP is accepted only for explicit loopback base URLs for local fixtures.
- Redirect following and ambient proxy detection are disabled. The caller must deliberately select a custom base URL before a credential can be sent there.
- API key header values are marked sensitive; configuration, client, raw response and API error summaries avoid printing credential or body contents. Explicit response data access can contain sensitive provider data.
- Administration bindings require an explicit separate admin key; normal resources never use it and admin resources never fall back to an ordinary credential. Generated admin DTO and indexed-page Debug output omit wire values. Webhook create, rotate-secret and test forbid retries even when caller options authorize replay. Explicit serializers and raw bodies can contain issued secrets; handle them accordingly.
- A default retry budget applies only to read methods. Retrying mutations requires an explicit stable idempotency key. Retries do not replay a successful open stream or a failed body read.
- Bounded response, upload, download and SSE event sizes protect local memory; per-call size limits can only narrow configured budgets. Explicit deadlines bound transport attempts. Multipart filenames must be safe basenames; file input uses explicit caller-owned bytes, with no implicit filesystem read or write.
- Webhook verification uses locked Ring HMAC-SHA256 and subtle constant-time comparison over exact valid UTF-8 bytes, a bounded replay window, strict secret decoding and explicit required header handling. The standalone verifier needs no API key; configuration and verifier Debug redact secrets. Verify before parsing. No replay-state storage or live callback endpoint is created automatically; applications must implement processing idempotency.
- Use fake keys/fixtures for tests, never commit `.env`, and independently evaluate the SDK and dependencies before deployment.

Do not submit credentials, private payloads, or exploit details in a public issue. If repository private vulnerability reporting is available, use it for sensitive reports; otherwise use the project maintainer's established private contact channel. Report non-sensitive defects with sanitized examples.
