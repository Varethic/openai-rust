# Current parity scope

Reference: [openai-python 3e432ed070623e8b2ea7e131d06b297ca0d36b73](https://github.com/openai/openai-python/tree/3e432ed070623e8b2ea7e131d06b297ca0d36b73).

| Resource | Indexed REST actions included |
| --- | --- |
| Models | list, retrieve, delete (3) |
| Responses | create, retrieve, delete, cancel, compact, input_items.list, input_tokens.count (7) |
| Chat Completions | create, retrieve, update, list, delete, messages.list (6) |
| Embeddings | create (1) |
| Moderations | create (1) |
| Files | create, retrieve, list, delete, content (5) |
| Uploads and Parts | create, cancel, complete, parts.create (4) |
| Batches | create, retrieve, list, cancel (4) |
| Audio | transcriptions.create, translations.create, speech.create, voices.create/delete, voice_consents.create/retrieve/update/list/delete (10) |
| Images | generate, edit, create_variation (3) |
| Vector Stores | create, retrieve, update, list, delete, search; files.create/retrieve/update/list/delete/content; file_batches.create/retrieve/cancel/list_files (16) |
| Fine-Tuning | jobs.create/retrieve/list/cancel/list_events/pause/resume; jobs.checkpoints.list; checkpoints.permissions.create/retrieve/list/delete; alpha.graders.run/validate (14 named, 13 distinct verb/path pairs) |
| Conversations | create/retrieve/update/delete and items create/retrieve/list/delete (8) |
| Beta Responses | create/retrieve/delete/cancel/compact, input items list and input tokens count (7) |
| Evals | eval CRUD/list, run CRUD/list/cancel, output items retrieve/list (12) |
| Legacy Completions | create (1) |
| Decisions | create (1) |
| Safety | alerts and cases (2) |
| Administration | all 167 indexed organization/project administration operations |
| Other ordinary resources | beta Agents/Assistants/Threads/ChatKit (101), Webhooks (8), Containers (7), Skills (7), Live (6), Realtime (6), Videos (5) |
| Special transports | binary artifact/container/live/skills/video content (6), Agents event SSE (1), conditional and forced multipart files/skills/video/provenance (8), raw or typed multipart Realtime SDP (1) |

Total: 429 indexed method names / 427 distinct verb/path pairs, counting the indexed deprecated Files retrieve_content alias and the Fine-Tuning permissions retrieve/list methods separately by name. The previous 74 summary excluded the deprecated alias. Helpers do not add distinct REST routes. See [the active goal and exact pinned crosswalk](Goal.md). Alpha grader endpoints are deprecated at the pin; offline fixtures demonstrate only SDK request/response behavior.

Responses CreateStream/RetrieveStream and Chat CreateStream return an incremental native SSE reader. Content is decoded to selected typed event records or caller-selected Serde models. This is not a Python-managed stream accumulator, automatic schema reflection, tool runner, callbacks, or websocket client.

Initial shared behavior includes explicit environment/config loading, fixed-origin relative paths, auth metadata, HTTP status/typed errors with raw body access, bounded response reads, safe retries (different policy from Python), safe header options, transport timeout, raw/typed JSON, cursor continuation guards and bounded async futures.

Media/data scope adds multipart file and upload parts, exact binary reads, guarded chunked upload with confirmed partial IDs, and bounded file processing polls. Embeddings decode implicit base64 float32 and preserve explicit wire vectors, including lossless JSON number storage; strict typed responses still reject missing/null typed data, while raw responses preserve it. Legacy text download uses lossy UTF-8 interpretation; the complete HTTPX charset-selection semantics are not replicated. Multipart byte limits count retained payload/metadata rather than exact encoded transport overhead. Files and upload parts default to application/octet-stream unless the caller supplies a MIME type; filename-extension MIME inference is not claimed. Upload helpers use supplied in-memory bytes, not Python file-like/path objects or automatic concurrent part uploads.

Images use typed common request fields and explicit null/missing distinction, with reference-only JSON and attachment-driven multipart edit. Generate/Edit SSE uses typed partial/completed records with provider data retained where represented. Broad common media enums accept some values outside a particular operation's literal set; model availability and operation-specific combinations remain service-validated. Transcription returns typed JSON/verbose/diarized or text according to the explicit requested format. Text translation/transcription uses lossy UTF-8 rather than HTTPX charset selection. Audio multipart nested arrays and file fields use bracket syntax, speech raw/open binary negotiates application/octet-stream, and explicit native speech SSE uses text/event-stream. These are portable ownership adaptations, not Python stream-object identity or automatic callback lifecycle.

Vector Stores typed common models and recursive filters/chunking cover the indexed routes; vector search and file content are noncursor pages. Fine-Tuning typed common jobs/events/checkpoints/hyperparameter/permissions represent known fields; complex polymorphic grader configuration remains JSON. Permission create is POST/noncursor, and permission list uses opaque last_id rather than last item ID. All seven indexed vector upload/poll helpers and both Video polling helpers now have actual native fixtures. Polling validates finite bounds, applies source helper headers, latches the first interval, starts deadlines after upload/attachment, and returns terminal in-flight responses even after deadline. Structured native batch uploads preserve input order, join started requests and report confirmed IDs on failure/no attachment; Python file-object identity, backend cancellation/completion order and all extra body/query options remain distinct. Default finite attempt safety bound differs from Python unbounded loops. Automatic cursor iteration remains incomplete.

Source-derived adapters in [IndexedRouteContracts.json](IndexedRouteContracts.json) project actual body and query fields, fixed beta query/header, encoded IDs and selected typed return shapes; each route is tested with synthetic loopback typed, raw and owned-open calls. The depth-bounded graph explicitly identifies dynamic fields; 30 indexed types are mapped (9 declared, 21 partial), not complete runtime or field-level parity.

Administration adapters in [AdminRouteContracts.json](AdminRouteContracts.json) map pinned admin credential requirement for all methods, preserve explicit next cursor/token modes, and enforce no retry on webhook creation, secret rotation and test. The independent Rust SDK requires an explicit dedicated admin credential and does not accept regular credentials for admin routes or vice versa. The four external-key request variants have distinct required fields and closed provider discriminants. Generated admin payload Debug and shared page Debug do not display wire values; serialization and raw body access are explicit. No real administrator endpoint is tested. The administration graph adds 99 mapped indexed types (66 declared, 33 partial); across both generated cohorts 129 public refs have structure mappings.

Extended [source contracts](ExtraRouteContracts.json) provide exact pinned beta features, two explicit idempotency headers, selected empty-response Accept and direct session/assistant streams; automatic tools, output schemas and managed asynchronous lifecycles are not implied. ChatKit list_items uses the actual source-local Data alias in the opaque cursor page, even though the public API index lacks a return link. All 16 originally excluded names now have distinct source-linked [special transport contracts and native fixtures](SpecialRouteContracts.json). Route-name set reconciliation is complete; not a full field or behavior claim. Across the generated cohorts, special records and typed webhook event catalog 260 public indexed type references are mapped (226 previous + 34 webhook); other references and deeper fields remain unidentified or dynamic.

Binary plans preserve exact response bytes and explicitly owned streams. Containers and Skills select JSON when file inputs are omitted, or multipart with single/repeated parts. Video file forms use forced multipart even without optional reference. The pin declares image/video reference-object unions but its file-extraction assertion rejects dictionaries; Rust supplies an explicit bracket-field alternate and tests serialization locally, not provider support or Python runtime equivalence. Realtime SDP uses raw application/sdp only with absent session; JSON session, including explicit null, is a non-file typed multipart part. Content provenance typed tagged outcomes and character/container-file response models remain source-shape focused.

Webhook verification is an offline explicit credential helper; all 33 pinned event union variants have signed native fixtures and 34 indexed structure references, with no dynamic fallback paths in this graph. Strict typed Unwrap verifies before decoding and supports a separate verified raw access path for unknown provider types. Rust bounds payload and headers, rejects duplicate required headers and malformed base64, and compares all bounded candidates with locked constant-time code; Python wrapper exception context and exact short-circuit call order do not apply. See [WebhookModelContracts.json](WebhookModelContracts.json).

The exact [pure path-case ledger](PinnedEmptyPathCases.json) records 436 pinned upstream test definitions mapped to 289 native prepared/raw and typed predispatch fixtures, plus 186 explicitly unrendered path definitions. This is a scoped source-test evidence floor, not overall parity.

Complete nested unions/defaults, raw and streaming response wrappers for every route, auto pagination, provider-specific Azure/Bedrock/Vertex authentication, workload identity, live/native API interoperability, managed Realtime, automatic structured-output helpers and Python runtime semantics remain incomplete or unverified. An endpoint binding is not a claim of exhaustive wire or behavioral equivalence. No overall 1:1 percentage is claimed for this initial release.
