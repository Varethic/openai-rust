# Opt-in strict wire validation

The source reference is `openai-python` commit `3e432ed070623e8b2ea7e131d06b297ca0d36b73`. These validators model the pinned JSON annotations, and do not emulate the Python reflection, Pydantic coercion/default generation, runtime class identity, or actual API availability. Existing typed, raw, and streaming APIs retain their behavior. Strict validation rejects unknown TypedDict input fields; callers using provider-specific extensions may deliberately keep the ordinary API instead.

- `WireContract::ValidatePublicWire` checks one source-qualified public model name. `PublicWireCanonical` returns its actual defining source. The interning graph covers 1,252 public references, 19,510 rules, 3,802 record nodes, and 3,456 literal nodes. None of the named public roots has an unresolved reachable rule in the source audit, but intentionally open `Any` and arbitrary JSON are still open.
- `WireContract::GetRouteWireInfo` exposes the pinned method, source, template, fixed query and logical location modes for all 429 indexed operations. `ValidateRouteWire` validates the selected logical location (ordinary body, streaming body, query, JSON result, or event) against the operation's actual source projection, not the entire Params dictionary. There are 150 complete body-branch graphs, 109 query, 406 result/page/format-dependent JSON, and 13 event graphs. Audio text formats, binary, empty responses and managed streams remain separate. Eighteen body branches have reachable non-JSON `FileContent`; those are explicit unsupported rules, not successful JSON-only contracts. A per-instance `Complete` means all rules visited for that value were proven, not every possible provider value. Multipart byte extraction and SDP framing require independent transport checks.
- `ValidateIndexedPlanBody` validates the body of an actual typed `IndexedRequest` before `RequestOptions`/extras are applied. It checks method, path template and fixed-query identity (including the stable/beta distinction), and selects the streaming annotation when applicable. It does not reconstruct logical query objects from encoded strings, prove merged request headers/options, send requests, or infer a unique logical operation when multiple names share an identical wire signature.
- Strict errors report bounded source field paths and failure kinds without echoing dynamic map keys, untrusted values, or request credentials. The JSON tree depth, node count, byte estimate, and recursive validation work are bounded. Input is an already parsed `serde_json::Value`; duplicate keys collapsed by the original parser cannot be reconstructed.

## Regeneration and verification

```powershell
python tools/GenerateWireCatalog.py --repo . --upstream-archive target/ParityInput/UpstreamPython.tar.gz --out src/PublicWireCatalog.json --check
python tools/GenerateWireFixtures.py src/PublicWireCatalog.json tests/fixtures/PublicWireFixtures.json --check
python tools/GenerateRouteWireCatalog.py --repo . --upstream-archive target/ParityInput/UpstreamPython.tar.gz --output src/RouteWireCatalog.json --check
python tools/GenerateRouteWireFixtures.py src/RouteWireCatalog.json tests/fixtures/RouteWireFixtures.json --check
cargo test --offline --locked --lib WireContract
```

JSON result samples now include bounded depth 4/3/2 nonempty representative collection items; every one of the 58 selected paginated result operations includes a nonempty source-derived item. Optional nested and union alternatives remain explicitly representative, not exhaustive.

The source-only generators produce 1,252 model exemplars, 3,802 record fixtures with 8,871 required, 5,081 nullable and 9,410 non-null field checks, and 678 route-location exemplars (minimum plus rich). These counts describe candidates, not upstream test-definition coverage or live compatibility. Deterministic generation, independent source-graph sanity and actual 11 native wire-graph tests passed in v0.17.0; counts represent source rule/exemplar checks, not expanded Python test definitions.


## Original raw response validation

Bounded ParseBoundedWireJson validates the original bytes with a duplicate-rejecting Serde visitor before any Value projection, including escape-equivalent member names and nested duplicates, trailing values, syntax, byte/depth/node limits. ValidateRawRouteResponse<T> validates the explicitly identified pinned operation's JSON result and decodes the caller's requested native typed model; WireValidation::Incomplete remains explicit and the caller retains the original RawResponse independently for status, headers and exact bytes. This is not automatic operation inference, final request/default/header validation or an assertion of a binary/SSE schema. Explicitly unmodeled binary routes reject JSON validation rather than invent a result contract. All four original raw-wire fixtures and the dedicated typed grader metadata/required alias regression passed. Ordinary unvalidated request handling is unchanged; the previously invalid grader projection now represents its actual pinned structured metadata.
