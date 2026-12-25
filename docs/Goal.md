# Rust SDK parity goal

**Status: Active.** Target: idiomatic, independently developed Rust equivalents of the accessible public behavior in [the pinned OpenAI Python SDK](https://github.com/openai/openai-python/tree/3e432ed070623e8b2ea7e131d06b297ca0d36b73). This is not a claim of current parity, an official OpenAI SDK, nor a promise of Python runtime identity.

## Objective baseline (published v0.3.0)

The official public source archive SHA-256 is `8835c08e1bc2499fbe74a81007f5397e16e669eecaf14c44a65d225e0cea8949`. All six linked API indexes and pinned test source files are inventoried without executing upstream code.

| Dimension | Denominator | Baseline evidence |
| --- | ---: | --- |
| Named indexed REST method bindings | 429 | 75 compiled/native route-fixture bindings (17.482517%); includes indexed deprecated file-content alias |
| Distinct verb/path pairs | 427 | 73 (17.096019%) |
| Indexed SDK helpers | 30 | 4 partial explicit Rust representations; complete helper audit pending |
| Module-qualified indexed public type references | 1,252 | Canonical mapping audit pending; existing typed DTOs are not counted speculatively |
| Pinned upstream test declarations | 6,422 | Whole-definition assertion mapping pending; 78 actual Rust native tests and 3 compile-only docs already verified |

The prior 74-action summary excluded the deprecated file-content alias. Neither counting convention measures overall behavioral parity. The index also has two same-route method pairs: Files content/retrieve_content, and Fine-Tuning checkpoint permissions retrieve/list.

## Published milestone (v0.14.0)

The internal model compilation split preserves all audited v0.13.0 source identities, behavior counts and public module/type paths; see [workspace organization](Workspace.md).

429 of 429 named method bindings, 427 of 427 distinct verb/path pairs, each linked to an actual native route fixture. The bounded generated graph maps 1,052 source-qualified type references (545 declared structures, 463 partial structures, 44 actual native alias alternates); 200 indexed type references remain unreconciled. These are not complete semantic model claims. All 30 indexed helper names are reconciled to native mappings, explicitly partial. 1,552 source-test definitions have partial evidence and 2,148 are verified native alternates (2,148 of 6,078 SDK-facing definitions, 35.3406% scoped verified evidence floor, not a complete semantic parity percentage). The 54 ordinary explicit-SSE source definitions formerly excluded are now traced to 13 passing actual native literal stream fixtures (24 whole native alternates,30 partial). A deterministic pure path source audit adds 436 exact test definitions from 289 actual native cases; 186 other path definitions are explicitly unrendered. The exact [positive literal matrix](PinnedOrdinaryCases.json) adds 524 actual native cases representing 2,420 generated upstream definitions, with 1,284 verified whole alternates, 1,136 partial, and 750 explicitly unrendered. Every actual case executes a typed call, buffered raw decode and owned-open decode/closure against independent loopback wire expectations; source Python warnings, dynamic model shapes and runtime identity are not assumed. The [strict stable alternate matrix](StrictStable.md) covers 442 previously unrendered positive definitions (208 whole,234 partial, four already partial and deduplicated) across 94 actual native literal fixtures and 68 pure path definitions from 41 new negative fixtures. Seven exact query fixtures cover nine whole portable source definitions and one partial. Historical Assistants remains compatibility-only; full observed poll matrix improves existing partial row. The explicit provider fixtures now audit pinned Azure deployment rewriting/dot-segment guards and exact Bedrock/Vertex input validation; deliberate stricter escaping and missing SigV4/ADC/auth lifecycle remain partial. The additional [transport evidence](LiteralTransportCases.md) maps 194 source definitions across 90 actual native cases, with 90 new whole alternates (including two previous partial upgrades) and net 102 partial rows; no Python deprecation warning equivalence assumed. Two Beta cohorts add 189 indexed refs, and eight specific typed field fixtures verify inherited optional non-null `async` fields in existing and new strict models. The exact previously excluded 16 names are all reconciled in SpecialRouteContracts.json, with independent source-AST dispatch and fixture identity checks. AuditParity reports an empty missingRouteNames set; route-name completeness does not prove every operation behavior.

## Verified milestone (v0.15.0)

All remaining 200 source-qualified Beta references are structurally mapped and native-codec tested, for 1,252/1,252 indexed references (645 declared structures, 557 partial structures, 50 actual native structural alternates). Exact regeneration of all twelve deterministic model cohorts, full native 2,717/2,717, documentation 3/3, independent consumer 16/16, locked offline check/fmt/strict Clippy, and compilation of ten local package archives passed. This is not complete nested schema or behavioral parity.

The [remaining exact literal source matrix](RemainingLiteralCases.md) maps 178 previously unreviewed generated source declarations to 46 passing native fixtures, plus one passing native shared request-type check for Video create/create-and-poll. The [retry policy](RetryPolicy.md) prevents excessive or overflowing positive HTTP Retry-After hints from silently scheduling an earlier retry, preserves original API error response headers, and passes exact pinned retry parameter probes. The 52-source retry-observer review remains conservative (22 partial, 28 missing, 2 unverified). The SDK-facing verified whole-definition evidence floor is **2,285/6,078 (37.5946%)**, 1,624 partial, 28 missing, 2 unverified and 2,139 not reviewed; all 3,793 generated resource source declarations are classified. No overall percent claim.

## Verified milestone (v0.16.0)

Explicit deprecation observer coverage, client default header/query copy/merge/replace, and bounded owned reader/selected path uploads passed the actual native, compile-negative, independent consumer and local package gates. Exact 583 updated definitions: 274 prior warning partials and nine newly audited definitions gained whole native-alternate evidence, 298 dynamic result rows stay partial and two new client default rows stay partial. The SDK-facing floor is now 2,568/6,078 (42.2507%), with 1,352 partial, 28 missing, two unverified, and 2,128 not reviewed. v0.16.0 passes 2,728 native tests, 6 documentation tests (including three new compile-negative cases), 18 independent consumer tests, strict Clippy, locked offline check/format and ten actual local package verifications. The same 170 external locked registry identities are retained. This is scoped review evidence, not general SDK parity.

## Durable evidence and reproduction

- [ApiInventory.json](ApiInventory.json), [TypeInventory.json](TypeInventory.json), [BehaviorInventory.json](BehaviorInventory.json): exact source identities at the pin. Native test count is separate from Python test-definition count.
- [ApiBindings.json](ApiBindings.json): native tested method bindings plus explicitly partial helper crosswalk. Entries name actual Rust source and exact fixture functions.
- [TypeBindings.json](TypeBindings.json): source-qualified type mapping; count only audited native declarations or documented faithful alternates.
- [BehaviorEvidence.json](BehaviorEvidence.json): per-source-definition audited status, actual native fixtures, limitations, transport and runtime differences. Complete credit requires every material assertion and applicable parameter case tested; missing/unreviewed cases receive no credit.
- `tools/AuditParity.py --upstream-archive target/ParityInput/UpstreamPython.tar.gz` verifies the official source hash, all inventories and ledger declaration/fixture links. Python stdlib only; it does not run Python SDK code. Obtain the archive from the pinned public GitHub repository, keep it under ignored `target/`, and verify exact SHA-256.

The SDK-facing review inventory is 6,078 test definitions (3,793 generated resource, 1,351 SDK-library, 934 crosscutting). The remaining 236 example application and 108 Python repository-workflow definitions are a separate scope, not silently counted as missing SDK API behavior. Python-only assertions must be individually justified; a portable assertion mixed with Python-specific identity is not blanket N/A. Statuses: verified-equivalent, verified-alternate, partial, missing, unverified, not-applicable; unreviewed is implicit. The entire test-definition inventory is not parameter-expanded tests or every possible API input. Publish only explicitly scoped verified evidence floors, never an estimated weighted overall parity percentage.

## Completion checklist

- [x] All 429 indexed method bindings at the named route-fixture level; verify exact verb, path, fixed queries, encoded IDs, request body/query placement, auth/header policy and actual response mode with native loopback fixture coverage.
- [x] All 30 indexed helper names mapped to actual native-tested partial implementations.
- [ ] Complete helper behavior and source fixtures: cancellation, retries/policy, managed typed message outputs, explicit tool dispatch, and error semantics.
- [x] All 1,252 indexed public type references mapped source-qualified with native codec/structural fixture evidence and distinct declared/partial/alternate counts.

- [ ] Complete every type's nested field and behavior semantics: aliases versus genuinely distinct records/unions; exact requiredness, omitted vs explicit null, wire names, literal/discriminator sets, nested graphs and provider extensions.
- [ ] Source-derived behavior ledger for all applicable portable assertions, including generated route cases and specialized upstream tests. Distinguish full equivalent, idiomatic alternate, partial, missing or unverified.
- [ ] Complete shared core: raw/open/typed requests, credentials/providers, safe transport/error/detail handling, retries/deadlines, per-call options, pagination, binary/multipart/SSE, structured parsing and managed lifecycle.
- [ ] Independent public consumer fixtures, Windows-native gates and appropriate cross-platform testing. Real provider calls, audited native TLS/live interoperability, or secrets require separate explicit authorization; local mocks do not establish those claims.

Priority sequence after indexed route/type-name coverage: close source-reviewed ordinary warning and wire contract cases, then common client retry observers, native socket/auth/provider fixtures, structured stream/typed output lifecycle, and explicit caller-owned tool-runner and remaining specialized source-test behavior. Source inventories and actual test reports continually update the priorities. Implement and test coherent increments rather than speculating. Each verified increment updates CHANGELOG and the evidence ledger, uses SemVer, passes Cargo formatting/check/strict Clippy/native tests, and is published as an annotated dev tag when authorized. No force, credentials, live model calls, or CI. The single assigned Rust agent owns the project until the user changes scope.
