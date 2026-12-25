# Architecture

The public SDK library remains `openai` (Cargo package `openai-rust`), with resource accessor methods on a cloneable async Client. Internal generated model cohorts are compiled as separate versioned workspace dependencies and re-exported under the same module paths. A shared wire crate owns the identical Optional, Omittable and RequiredNullable types used by both resource and strict model code. See [workspace organization](Workspace.md).

- Config validates credentials, HTTPS/loopback base URL, metadata, retries, deadlines and byte limits. RequestOptions restricts reserved headers and makes mutation replay opt-in. Providers add explicit origin-scoped Azure API-key/bearer, Bedrock bearer and Vertex bearer. Only the configured provider owns authentication; callback refresh occurs each attempt within remaining request deadline, with redacted failures and no redirects/ambient discovery.
- Client owns the reqwest connection pool. It separates request construction, status classification, raw response buffering, typed Serde decoding and transfer ownership.
- Error distinguishes request validation, network category, HTTP/API failure, malformed JSON, byte limits, SSE protocol and pagination.
- Streaming owns one response and incrementally parses SSE framing across transport chunks, including CR, LF, CRLF and UTF-8. The caller receives raw or typed JSON events; no automatic reconnect/tool execution is implied.
- Multipart keeps bounded ordered immutable text/file parts. Filename/header metadata are validated before dispatch, content stays caller-owned, and forms are rebuilt only under explicit replay policy. BinaryStream owns a body and exposes exact received bytes with an independent cumulative limit; it does not write files implicitly. RequestOptions can narrow global response/upload/download/SSE event bounds. MediaForms translates typed nested JSON to bounded bracket fields, repeats array parts and omits multipart nulls. JSON-only image edits retain nulls. Audio speech negotiates application/octet-stream separately from Files application/binary; explicit multipart SSE uses the same owned reader.
- Pagination provides bounded repeated-cursor guards. CursorPage applies the resource cursor contract; individual list methods return a page.
- Concurrency runs bounded futures without detached work, returning results in input order.
- Models, Responses, Chat, Embeddings, Moderations, Files, Uploads, Batches, Audio, Images, VectorStores and FineTuning contain resource-specific typed request/response models. Unknown provider fields or still-unmodeled variants are represented where documented by explicit JSON values.

- IndexedRequest and IndexedResources provide credential-free source-derived typed plans for the new JSON families, explicit bounded wire projection, raw/open/event transfer, and distinct cursor contracts. The deterministic AST generator records canonical types, dynamic fallbacks, body/query placement and actual fixture identities.

- AdminResources is a separately generated source cohort. Config keeps separate sensitive ordinary/admin credential slots; source-derived admin plans enforce admin authorization after per-call options, and three pinned webhook actions forcibly disable retry. Debug output for generated admin data and shared indexed pages is redacted. Next cursor and token page continuation use the correct query key.

- ExtraResources extends the existing Beta resource root with independent typed source-derived resource families. It applies pinned fixed feature headers and idempotency only through internal route plans, negotiates the source-specific empty Accept, preserves typed raw/open modes and directly exposes selected SSE entrypoints; no automatic tool execution.

- SpecialResources implements final typed multipart and binary route cohort, credential-free plans with raw/open response ownership, pinned Accept and beta requirements and SSE-only agent events. Realtime call SDP uses raw bytes or filename-free MIME-tagged SDP/JSON multipart, with bounded upload preflight and explicit missing/null difference. Source-derived special contract checker verifies exact name/verb/path/source hash, transport and local fixture.

- Webhook and WebhookTypes implement offline verification with the pinned HMAC-SHA256 signed bytes, raw/prefixed secret, original timestamp and replay bounds. Ring and subtle were already checksum-locked and are now direct dependencies for HMAC and constant-time comparison. Explicit verified typed/raw decode is separate from outbound HTTP.

- Structured, StructuredChat and StructuredResponses provide explicit caller-provided schema/Serde traits, bounded recursive strict schema transformations, typed finish errors with redacted Debug and opt-in snapshot, strict function matching, independent final-answer output parts, and owned managed SSE. No tool callbacks/execution or reflection is implied.

- CommonPublicTypes, four Data/Admin/Live/Realtime cohorts, three Responses public cohorts and four Beta public cohorts provide strict source-qualified DTOs, literal enums, non-lossy union decoding, required-null/omitted-nonnull distinctions and explicit raw extension boundaries. IndexedRequest.DecodeAs retypes an unchanged credential-free wire plan.

- StrictStableResources provides explicit `Client::StrictStable()` typed plans for 63 existing manual ordinary JSON routes, independent source-derived request fields and result envelope, three actual typed/raw/open transport uses per literal case. Twelve non-JSON or special normalizer routes remain with their existing specific adapters. QueryString provides bounded ordered nested query Items/Stringify with repeat/comma/brackets/indices and dots/brackets formats.

- AssistantWorkflows, AgentFiles and AgentTurns add bounded source-specific poll/stream helpers, preflighted explicit file snapshots and confirmed partial staging ownership, paged exact session/turn/path artifact reads, then an actual subscribe-before-submit Agent turn state machine. Tools and output writers are caller-controlled; no automatic remote tool invocation or file overwrite.

- Workflows provides explicitly bounded native vector/video polling and upload/attach orchestration. The first server interval is latched, creation-only options stay at creation, deadline accounting starts at poll, and structured concurrent uploads keep ordered confirmed IDs without detached workers or automatic remote cancellation.

The transport uses the crates.io packages recorded in Cargo.lock: reqwest with rustls, serde/serde_json, Tokio, futures-util, httpdate and base64. All resolved registry entries have Cargo checksums. The SDK does not implement TLS cryptography itself.
