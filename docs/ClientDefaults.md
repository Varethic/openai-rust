# Client-scoped defaults

Explicit `DefaultUpdate::Keep/Merge/Replace` prevents the Python copy method's mutually exclusive combinations by native type design. Custom headers are case-insensitive, per-call options override defaults, and configured default query pairs preserve repeated values while explicit same-name request pairs replace the entire default group. Effective defaults are merged before provider routing/signing; protected credential, transport, client-language and idempotency headers retain their existing validation. Config/Client Debug redacts values. The copied Client retains its credential, origin and shared transport.

Pinned source `tests/test_client.py` has paired sync/async `test_copy_default_headers`, `test_copy_default_query`, `test_default_query_option`, `test_default_headers_option`. The first six are verified whole native alternatives through the actual fixtures and mutually exclusive native compile-negative documentation case; the last two deliberately remain partial because Python allows overriding X-Stainless-Lang and Rust protects its genuine transport identity. Rust awaiting replaces the Python backend matrix. This is not a complete source query-object/coercion or client-copy parity claim.

Verified focused and integrated native Windows fixtures and actual compile-negative documentation test in v0.16.0.
