# Source-qualified strict model cohorts

`CommonPublicTypes` is an additive independent native Serde model graph for 142 previously unreconciled pinned public type references. It includes actual aliases, concrete records, finite literal enums, and root unions expanded into source-resolved concrete arms. It is not a complete model-runtime clone. The original resource implementations stay available for permissive provider extensions.

Generated model cohort source files are in the internal workspace crates; the public names and shared field types remain unchanged. Each cohort configuration records the exact source location and deterministic regeneration follows it. See [workspace organization](Workspace.md).

The graph uses required-nullable, optional-nullable and omitted-nonnull distinctions. Strict request records reject unknown fields; response records preserve extra data. Untagged unions try source-order members and accept one only if its serialization preserves all supplied fields; equivalent mathematical safe JSON numeric values are recognized without equating rounded big integers. Genuinely overlapping shapes may still select a source-order alternate. Bounded nested dynamic fields and ambiguous unions are explicitly listed as partial representations.

The public `IndexedRequest::DecodeAs::<U>()` changes only the selected Serde response type. It preserves method/path/query/body, auth, idempotency, pinned headers and per-call options. A native integration fixture uses this to decode a real Conversations item GET into the strict `PublicConversationsConversationItem` union.

Reproduce against the exact pinned public archive:
```
python tools/GeneratePublicTypes.py --upstream-archive target/ParityInput/UpstreamPython.tar.gz --cohort docs/CommonPublicCohort.json --check
cargo test --offline --locked --test CommonPublicTypeTests --test StructuredTests
```

The source-qualified contract inventory (`CommonPublicTypeContracts.json`) names each native type, actual source identity, field presence/nullable metadata, fixture, alias class and explicit dynamic paths. 142 Common root fixture tests pass, including broad Conversation union sample branches. Four additional tested cohorts (`DataPublic1`, `LivePublic1`, `RealtimePublic1`, `RealtimePublic2`) contribute 40 + 76 + 100 + 16 = 232 distinct indexed source references, 371 records, 413 finite literal enums, 71 unions, 33 aliases and 222 explicit nested dynamic paths. Exact source-qualified mapping/declaration/fixture identities across all strict cohorts can be checked with `python tools/CheckPublicTypeCoverage.py --upstream-archive target/ParityInput/UpstreamPython.tar.gz --regen`. Three additional Response public cohorts (`ResponsePublic1`/`2`/`3`) add 100 + 100 + 29 = 229 source-qualified refs, 801 records, 978 literal enums, 69 unions, 38 native aliases and 452 explicit dynamic paths. Total published type mappings 863/1,252 (470 declared,357 partial,36 native alias alternates); not exhaustive nested field, runtime default/coercion or behavioral parity.
