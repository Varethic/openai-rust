# Current parity scope

Reference: [openai-python 3e432ed070623e8b2ea7e131d06b297ca0d36b73](https://github.com/openai/openai-python/tree/3e432ed070623e8b2ea7e131d06b297ca0d36b73).

| Resource | Indexed stable REST actions included |
| --- | --- |
| Models | list, retrieve, delete (3) |
| Responses | create, retrieve, delete, cancel, compact, input_items.list, input_tokens.count (7) |
| Chat Completions | create, retrieve, update, list, delete, messages.list (6) |
| Embeddings | create (1) |
| Moderations | create (1) |
| Files | create, retrieve, list, delete, content (5) |
| Uploads and Parts | create, cancel, complete, parts.create (4) |
| Batches | create, retrieve, list, cancel (4) |

Total: 31 indexed REST actions, plus a deprecated Files content alias and selected helpers (explicit bounded wait and sequential upload of caller-owned bytes).

Responses CreateStream/RetrieveStream and Chat CreateStream return an incremental native SSE reader. Content is decoded to selected typed event records or caller-selected Serde models. This is not a Python-managed stream accumulator, automatic schema reflection, tool runner, callbacks, or websocket client.

Initial shared behavior includes explicit environment/config loading, fixed-origin relative paths, auth metadata, HTTP status/typed errors with raw body access, bounded response reads, safe retries (different policy from Python), safe header options, transport timeout, raw/typed JSON, cursor continuation guards and bounded async futures.

Media/data scope adds multipart file and upload parts, exact binary reads, guarded chunked upload with confirmed partial IDs, and bounded file processing polls. Embeddings decode implicit base64 float32 and preserve explicit wire vectors, including lossless JSON number storage; strict typed responses still reject missing/null typed data, while raw responses preserve it. Legacy text download uses lossy UTF-8 interpretation; the complete HTTPX charset-selection semantics are not replicated. Multipart byte limits count retained payload/metadata rather than exact encoded transport overhead. Files and upload parts default to application/octet-stream unless the caller supplies a MIME type; filename-extension MIME inference is not claimed. Upload helpers use supplied in-memory bytes, not Python file-like/path objects or automatic concurrent part uploads.

The full pinned API inventory, other resources, complete nested unions/defaults, raw and streaming response wrappers for every route, auto pagination, provider-specific Azure/Bedrock/Vertex authentication, workload identity, live/native API interoperability, managed Realtime, automatic structured-output helpers and Python runtime semantics remain incomplete or unverified. An endpoint binding is not a claim of exhaustive wire or behavioral equivalence. No overall 1:1 percentage is claimed for this initial release.
