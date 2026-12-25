# Explicit per-call JSON/query extensions and API error-code projection

`RequestOptions::WithExtraJson` adds a bounded object overlay. Its top-level keys replace the caller's original JSON object fields, including explicit null and falsy values. Omitted original body becomes the extra object. This never overwrites or mutates the caller's retained value or request plan. Scalar bodies and multipart/SDP reject a JSON overlay rather than silently ignoring it. The explicit overlay is validated for bounded JSON shape before dispatch; callers may opt into the existing strict source rule validator, which now checks `IndexedRequest::EffectiveBody()` including extra fields. `Body()` still exposes the original prepared body.

`WithExtraQuery` replaces all matching current query pairs while retaining unrelated defaults/caller parameters and the supplied order of repeated values. The new option cannot set the source-fixed `beta` or provider-controlled `api-version` keys (case-insensitive). Merging occurs before provider routing, signing and serialization. Existing custom-header restrictions and credential/origin/replay policy are unchanged. The options are explicit, open protocol extensions rather than a promise that an arbitrary patch is valid for every provider route. They do not automatically modify multipart fields, allow absolute-request URLs, or emulate every Python custom transport.

`ApiError::Code()` returns a diagnostic string for a provider code: absent/null remains none, strings including empty remain exact, and numeric values become their string form. The original JSON code and raw response are retained. Boolean values use True/False spelling; composite values are rendered as JSON, not arbitrary Python object repr. Debug/Display remain redacted. The pinned SDK's six exact integer/string/null/absent cases, raw binary/JSON result, three extra request-option families and base-path behavior are tested by synthetic localhost fixtures. Raw native response values and Linux/Windows backend identity are not Python HTTPResponse objects; custom backend variants and literal non-IP loopback allowances remain partial.

Source crosswalk is generated from the checked pin below. All nine native request-extra fixtures passed; exact 13 pinned definitions remain individually scoped as verified alternate or partial.

```powershell
python tools/CheckRequestExtrasCases.py --upstream-archive target/ParityInput/UpstreamPython.tar.gz --fixture tests/RequestExtrasCases.rs --output docs/RequestExtrasCases.json --check
```
