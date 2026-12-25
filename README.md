# openai-rust

An independent, asynchronous OpenAI-compatible SDK written in Rust. It is not an official OpenAI library, and it is not affiliated with or endorsed by OpenAI. Its reference is [openai-python at commit 3e432ed070623e8b2ea7e131d06b297ca0d36b73](https://github.com/openai/openai-python/tree/3e432ed070623e8b2ea7e131d06b297ca0d36b73).

## Current scope

Version 0.20.0 adds explicit per-call JSON/query extensions and raw-preserving model records, bounded source-aware indexed pagination with effective cursor precedence, and observed file-processing polling. v0.20.0 passed 3,151 native tests, 6 documentation tests, 26 independent consumer tests, locked offline check/format, strict Clippy, and ten actual local package compilations. Both exact lock graphs retain the same 180 external registry identities. See [request options](docs/RequestExtras.md), [indexed pagination](docs/IndexedPagination.md), [wire model records](docs/WireModelRecords.md), and [file processing](docs/FileProcessingObservation.md).

Version 0.19.0 adds explicit bounded authenticated WebSockets, scoped trusted certificate roots, AWS SigV4, ordered typed Chat streaming events and sparse terminal compatibility, opt-in rate-limit retry budgets and exact synthetic webhook fixtures. v0.19.0 passed 3,119 native tests, 6 documentation tests, 24 independent consumer tests, locked offline check/format, strict Clippy, and ten actual local package compilations. Both exact locked dependency graphs retain the previous 170 registry identities and add only the ten authenticated pinned socket dependencies (180 total). See [socket and SigV4](docs/SocketAndSigV4.md), [Chat events](docs/ChatStreamEvents.md), [sparse terminal result](docs/ChatSparseTerminal.md), [429 budget](docs/RateLimitBudget.md), and [webhook fixtures](docs/PinnedWebhookBehavior.md).

Version 0.18.0 adds native retry/call observation with explicit fallible diagnostics, immutable raw/owned-body summaries, stable/beta Responses bounded raw/owned typed wrappers, embedding parser allocation and wire fidelity, and exact SSE decoder and post-head body-fault fixtures. v0.18.0 passed 3,074 native tests, 6 documentation tests, 22 independent consumer tests, locked check/format, strict Clippy, and ten actual local package compilations with 170 unchanged external registry identities. See [native observers](docs/NativeRetryObservation.md), [embedding behavior](docs/EmbeddingBehavior.md), [response wrappers](docs/ResponseWrappers.md), [SSE decoder cases](docs/SseDecoderCases.md), and [stream body faults](docs/StreamBodyFaults.md).

Version 0.17.0 adds opt-in exact pinned JSON wire annotation validation, bounded original-byte duplicate-key checks, explicit canonical item typed alternatives, and a strengthened source-result fixture matrix. v0.17.0 passed 3,029 native tests, 6 documentation tests, 20 independent consumer tests, locked check/format, strict Clippy, and ten actual local package compilations with 170 unchanged external registry identities. See [wire contracts](docs/WireContracts.md), [typed canonical items](docs/CanonicalItems.md), and [deep representative result evidence](docs/WireLiteralUpgrade.md).

Version 0.16.0 adds explicit source-pinned deprecation callbacks, safe client default query/header copy options and bounded owned reader/selected path chunk uploads. v0.16.0 passes 2,728 native tests, 6 documentation tests (including three new compile-negative cases), 18 independent consumer tests, strict Clippy, locked offline check/format and ten actual local package verifications. The same 170 external locked registry identities are retained. See [deprecation notices](docs/Deprecation.md), [client defaults](docs/ClientDefaults.md), and [owned upload sources](docs/UploadReader.md).

Version 0.15.0 adds the remaining two pinned Beta public model cohorts, an explicit safe Retry-After policy correction and the remaining source-literal transport fixture matrix. All 2,717 native tests, 3 documentation compile tests and 16 independent consumer tests pass on Windows, with formatting, locked offline check, strict Clippy and ten local package verifications. Existing consumers continue to depend on `openai-rust` and import `openai`. **Not complete Python SDK parity.**

- Models: list, retrieve, delete.
- Responses: create, retrieve, delete, cancel, compact, list input items, count input tokens; create and retrieve SSE.
- Chat Completions: create, retrieve, update, list, delete, list stored messages; create SSE.
- Embeddings and Moderations: create with typed text/token and multimodal inputs; default embedding base64-to-f32 normalization, explicit encoding preservation, and raw JSON access.
- Files: create, retrieve, list, delete, content, binary stream, legacy text content and bounded processing poll.
- Uploads: create, cancel, complete, parts.create and sequential in-memory chunked upload with explicit stage/partial progress reporting.
- Batches: create, retrieve, list, cancel.
- Images: generate, edit by JSON references or multipart assets, variation, and typed generation/edit SSE.
- Audio: transcriptions (JSON/verbose/diarized/text/SSE), translations, speech binary/SSE access, voices create/delete, voice consents create/retrieve/update/list/delete.
- Vector Stores: store CRUD/search, files CRUD/content, file batch create/retrieve/cancel/list files (16 named operations).
- Fine-Tuning: jobs and checkpoints, checkpoint permissions, two explicitly deprecated alpha grader operations (14 named operations, 13 verb/path pairs).
- Conversations, beta Responses, Evals, legacy Completions, Decisions and Safety: 31 additional named operations, source-derived typed JSON plans, raw/open response access, and beta/legacy SSE where applicable. Bounded nested annotations still use explicit JSON values.
- Administration: all 167 indexed method bindings for organization/project configuration, usage, credentials, webhooks and access management. Explicit dedicated administrator credential required. Generated admin DTO debug output redacts values; all tests use synthetic loopback data.
- Extended ordinary resource surface: Agents, Assistants/Threads, ChatKit, Webhooks, Containers, Skills, Live, Realtime and Videos (140 additional indexed methods). Fixed beta feature headers, typed direct session/assistant stream entrypoints and exact empty-response Accept are supported. All 16 previously excluded special transports now have explicit native adapters and fixtures: multipart containers/provenance/skills/videos, raw or typed multipart Realtime SDP, binary recording/artifact/content streams, and Agents SSE-only events. The complete named API index is reconciled (429/429; 427 distinct verb/path pairs), not complete request-field, helper, runtime or behavioral parity.
- Offline Webhook VerifySignature and typed Unwrap: all 33 pinned event discriminants, raw/prefixed secrets, original-byte HMAC, replay-window checks and explicit verified raw fallback. The verifier works standalone without an API key.
- All seven indexed Vector Store upload/poll workflows and both Video polling helpers: bounded deadline/attempt control, first server hint, actual native overlapped batch uploads with confirmed recovery IDs; no automatic remote cancellation.
- All 30 indexed helper names now have explicit native partial mappings, including eight legacy Assistants compatibility helpers (hosted API sunset August 26, 2026; use [Responses API](https://developers.openai.com/api/docs/guides/migrate-to-responses) for new integrations) and Agents file selection, upload staging, scoped binary artifacts and subscribe-before-submit owned turn SSE. Automatic tool handlers, full raw/typed event state and Python-specific semantics are not complete.
- Optional `Client::StrictStable()` typed ordinary request/result plans for 63 existing manual routes, source-literal native raw/open coverage and ordered [structured query serialization](docs/StrictStable.md). Existing ergonomic resource bindings remain; no additional indexed route names.
- Async authenticated HTTPS transport using reqwest and rustls, explicit config, bounded response bodies, typed errors with raw diagnostic bytes, explicit request options, cursor safeguards, bounded futures, guarded multipart and owned binary streams.
- Typed common requests and responses, sender-side missing/null/value distinction, selected dynamic extension values, and raw response access. All 1,252 indexed source-qualified public type references have native-tested structural mappings: 645 declared structures, 557 partial structures and 50 actual native structural alternates. This is not complete field/runtime parity.
- [Retry policy and response metadata](docs/RetryPolicy.md) and [remaining literal source cases](docs/RemainingLiteralCases.md) have native fixture evidence. The scoped whole-definition evidence floor is 3,947/6,077 (64.9498%); 98 definitions remain partial. One previously unreviewed Python-only NumPy discovery assertion is now individually classified not applicable. This is not an overall parity percentage.
- Explicit Azure API-key/bearer, Bedrock bearer or caller-supplied AWS SigV4 credentials, and Vertex bearer configurations with origin-bound credentials, validated endpoint paths and cooperative asynchronous token refresh. See [provider compatibility](docs/Providers.md); no automatic AWS/Google credential discovery, workload identity or live provider claim.

## Use from another Rust crate

The crate is available in [the development repository](https://github.com/Varethic/openai-rust) and has not been published to crates.io.

```toml
[dependencies]
openai = { package = "openai-rust", path = "../openai-rust" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust,no_run
use openai::{Client, Config, Error};
use openai::Responses::ResponseCreateRequest;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let client = Client::New(Config::FromEnvironment()?)?;
    let request = ResponseCreateRequest::New("gpt-4o-mini", "Hello");
    let response = client.Responses().Create(&request).await?;
    let _ = response;
    Ok(())
}
```

Set the API key explicitly through `Config::New` or `OPENAI_API_KEY` in the application's environment. `Config::FromEnvironment` also reads `OPENAI_BASE_URL`, `OPENAI_ORG_ID`, and `OPENAI_PROJECT_ID`. An administration-only configuration uses `Config::AdminOnly`; both credentials can be supplied with `WithAdminKey`, and explicit environment loading also recognizes `OPENAI_ADMIN_KEY`. The SDK never substitutes one credential class for the other and never reads a dotenv file. Explicit webhook configuration uses WithWebhookSecret or OPENAI_WEBHOOK_SECRET (or a standalone WebhookVerifier). Do not commit secrets.

```rust,no_run
use openai::{Client, Error};
use openai::Responses::{ResponseCreateRequest, ResponseStreamEvent};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let client = Client::FromEnvironment()?;
    let request = ResponseCreateRequest::New("gpt-4o-mini", "Hello");
    let mut stream = client.Responses().CreateStream(&request).await?;
    while let Some(event) = stream.NextJson::<ResponseStreamEvent>().await? {
        let _ = event;
    }
    Ok(())
}
```

The stream owns its HTTP response. Use `Next` for raw SSE data and metadata, `NextJson` for typed JSON events, and `Close` to stop reading. Dropping the stream releases the local body; this is not a guarantee of server-side cancellation.

For embeddings, omitted encoding requests base64 from the provider and normalizes encoded little-endian float32 vectors into numbers. Explicit encoding keeps the wire representation, and the raw response is separately available.

```rust,no_run
use openai::{Client, Error};
use openai::Embeddings::EmbeddingCreateRequest;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let client = Client::FromEnvironment()?;
    let request = EmbeddingCreateRequest::New("text-embedding-3-small", "Hello");
    let result = client.Embeddings().Create(&request).await?;
    for item in result.data {
        let _ = item.embedding.ToFloats()?;
    }
    Ok(())
}
```

File uploads and parts accept caller-owned bytes, never open arbitrary paths. Download APIs return bounded raw bytes or an owned binary stream; callers may explicitly write chunks to a destination they control. Upload mutation retries are not automatic by default. Partial chunked workflows report their confirmed progress, do not silently cancel/replay, and require caller reconciliation.

## Verification

Run the local, fixture-based suite without sending model requests:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Cargo can use `--locked --offline` once the locked dependency packages have been cached. Development uses the installed stable Windows MSVC Rust toolchain and locked crates. The scope is tested with native offline loopback mocks; a live provider/TLS handshake is not asserted. See [architecture](docs/Architecture.md), [coverage and limitations](docs/Parity.md), [Agents/Assistants workflows](docs/AgentWorkflows.md), [typed structured helpers](docs/Structured.md), [strict public models](docs/TypedPublicModels.md), [the active parity goal and evidence](docs/Goal.md), and [security](SECURITY.md).
