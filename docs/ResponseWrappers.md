# Buffered and owned JSON response wrappers

The indexed request plans expose `SendRaw` for a fully buffered HTTP result and `OpenRaw` for an owned response body. A buffered `RawResponse` has no remaining network response handle. `RawResponse::Parse::<T>()` parses the retained provider bytes without issuing another request.

`BinaryStream::ReadJson::<T>(maxBytes)` consumes a **fresh** open response through the same bounded chunk reader as `Next`. It accepts an explicit positive byte bound (up to 128 MiB, additionally constrained by the original stream limit). It closes on EOF or a transport/size failure; malformed JSON is reported with redacted details and the request identifier. An empty successful body parses as JSON null, including `()` for a 204 delete. It refuses a second parse or a parse after any caller-consumed bytes, without discarding an otherwise usable partially consumed stream. Invalid limit arguments do not consume or close the stream.

The pinned stable and beta Responses raw/open tests contain 40 previously partial source definitions across ten create/retrieve/cancel/compact/delete cases. The generated fixtures exercise both real synthetic loopback wire modes, exact original request parameters and beta query, native `X-Stainless-Lang: rust`, status/request ID, original raw bytes, source-derived rich typed response projection, and closure after bounded owned parsing. Empty delete bodies are verified explicitly. These are Rust alternate behaviors; there is no Python mutable response-object/context-manager identity, actual provider test, or blanket schema/behavior claim.

Regenerate from the exact checked pin and existing route wire fixtures:

```powershell
python tools/GeneratePinnedResponseWrappers.py --repo . --upstream-archive target/ParityInput/UpstreamPython.tar.gz --wire-fixtures tests/fixtures/RouteWireFixtures.json --output . --check
```

The generated case metadata is a source crosswalk, not proof that a test has passed. All ten generated native fixtures passed the release gate and exact regeneration; the 40 distinct source definitions are now verified native alternates in BehaviorEvidence.json.
