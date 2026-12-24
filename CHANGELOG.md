# Changelog

## 0.2.0

- Add 15 indexed REST actions across Embeddings, Moderations, Files, Uploads/Parts and Batches (31 total with 0.1.0), a legacy file content alias and explicit file processing/chunked upload helpers.
- Normalize implicit embedding base64 float32 values while preserving explicitly requested encoding and original raw responses; include finite/width/error guards.
- Add bounded multipart fields and owned file bytes with basename/content-type validation, protected nested/repeated fields, typed JSON/raw result and explicit mutation replay authorization.
- Add bounded binary raw/download streaming APIs with exact bytes, response metadata, explicit close, no automatic replay, and per-call size limits that cannot expand configured safety budgets.
- Reuse the already locked base64 crate as a direct dependency. No new remote publication, live provider calls, or CI.
- Verified on native Windows Rust 1.100.1: fmt check, strict Clippy, 51/51 native offline tests and 3/3 compile-only README doctests; zero failed/ignored. The previous 0.1.0 milestone passed 24 native tests and two compile-only examples.

## 0.1.0

- Initial Rust library and async HTTPS transport, secure configuration, typed API errors, raw responses, bounded request retries, SSE, pagination safeguards, and bounded futures.
- Models (3 REST actions), Responses (7 REST actions and streaming), Chat Completions (6 REST actions and streaming).
- Typed common wire models with explicit missing/null semantics and dynamic extensions.
- Isolated unit and loopback HTTP integration tests. No live provider calls.
- Public upstream reference pinned to openai-python commit 3e432ed070623e8b2ea7e131d06b297ca0d36b73; this is an independent initial implementation, not a full-parity release.
