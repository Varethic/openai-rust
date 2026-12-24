# Contributing

Use installed stable Rust and the locked crates. Run:

```text
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests must rely on local fixtures, isolated loopback HTTP, or injected data rather than production credentials. Preserve typed JSON field names on the wire, explicitly document unsupported variants, and add targeted positive and failure cases through the actual SDK entry point.

Do not add credentials, dotenv contents, provider response samples containing private information, or private keys to the repository. Change the lockfile intentionally and review dependency source and license metadata. For compatibility work use the exact pinned OpenAI Python SDK reference from the README; distinguish native Rust behavior from Python-specific runtime behavior.
