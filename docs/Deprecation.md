# Explicit runtime deprecation diagnostics

The pinned OpenAI Python source declares 73 public runtime notices (63 HTTP resource names and ten helper names). `Deprecation::OperationDeprecation` exposes the exact source name/message. `Config::WithDeprecationObserver` optionally receives the static native `DeprecationNotice` at the resource call boundary. The default remains silent, not a global warning filter; this Rust callback does not emulate Python warning class, stacklevel, filtering, logging or reflection. Callbacks are synchronous caller-owned functions and should not panic or perform expensive work. Request headers, bodies, identifiers and credentials are never included in the notice data.

The generated REST plans retain the notice when cloned, decoded as a different native response, or supplied request options. A successful `Prepare` is silent and credential-free; `Send`, `SendRaw`, `OpenRaw` and direct SSE emit once before dispatch. Invalid deprecated preparation emits once at the pre-dispatch failure boundary. The manual/special transport plans and helper entry points emit the corresponding actual source notice. Nested deprecated helper invocations may emit additional explicit native notices; raw internal poll retrievals are not promised to reproduce all Python nested filtering behavior. This does not imply historical provider endpoints remain available.

```rust
let config = openai::Config::New("synthetic-key")?
    .WithDeprecationObserver(|notice| {
        // The caller chooses how to record this static diagnostic.
        let _ = (notice.operation, notice.message);
    });
let _client = openai::Client::New(config)?;
```

Source verification: 55 generated legacy-route plans include exact native callback assertions for direct, buffered raw, owned open and applicable invalid ID paths; manual/special code adds the remaining explicit route/helper notice boundaries. `docs/DeprecationFixtureSelection.json` freezes 157 exact existing source-literal test bodies with 526 previously partial Python warning definitions; the generator adapters preserve all previous assertions and add actual observer event checks. The final manual/special literal fixtures include seven and five source groups respectively, mapped to 20+26 additional warning-asserting definitions. All exact literal fixtures and both additional metadata/clone/disable/helper boundary tests passed the native gate. 274 previously partial generated source definitions gained whole native-alternate evidence, while 298 remain bounded/dynamic response partials. No parity credit is granted merely for a static notice mapping or unchanged fixture source. Python-specific warning machinery remains an explicit native alternate.

Generated source must be reproduced from the pinned archive, then native fmt/check/Clippy/test/consumer/package gates. No hosted calls, credentials, CI, or registry publication.
