# Source-qualified strict model cohorts

`CommonPublicTypes` is an additive independent native Serde model graph for 142 previously unreconciled pinned public type references. It includes actual aliases, concrete records, finite literal enums, and root unions expanded into source-resolved concrete arms. It is not a complete model-runtime clone. The original resource implementations stay available for permissive provider extensions.

The graph uses required-nullable, optional-nullable and omitted-nonnull distinctions. Strict request records reject unknown fields; response records preserve extra data. Untagged unions try source-order members and accept one only if its serialization preserves all supplied fields; equivalent mathematical safe JSON numeric values are recognized without equating rounded big integers. Genuinely overlapping shapes may still select a source-order alternate. Bounded nested dynamic fields and ambiguous unions are explicitly listed as partial representations.

The public `IndexedRequest::DecodeAs::<U>()` changes only the selected Serde response type. It preserves method/path/query/body, auth, idempotency, pinned headers and per-call options. A native integration fixture uses this to decode a real Conversations item GET into the strict `PublicConversationsConversationItem` union.

Reproduce against the exact pinned public archive:
```
python tools/GeneratePublicTypes.py --upstream-archive target/ParityInput/UpstreamPython.tar.gz --cohort docs/CommonPublicCohort.json --check
cargo test --offline --locked --test CommonPublicTypeTests --test StructuredTests
```

The source-qualified contract inventory (`CommonPublicTypeContracts.json`) names each native type, actual source identity, field presence/nullable metadata, fixture, alias class and explicit dynamic paths. 142 actual root fixture tests pass, including broad Conversation union sample branches; this is not exhaustive nested field, runtime default/coercion or behavioral parity.
