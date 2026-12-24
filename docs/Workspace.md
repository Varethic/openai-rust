# Workspace organization

The Cargo package `openai-rust` remains the public SDK, with library name `openai`. Resource and transport code stays in the root crate. The eight strict source-qualified model modules are compiled separately to bound compiler peak work and avoid rebuilding unrelated generated models after transport changes.

| Internal package directory | Public SDK re-exports |
| --- | --- |
| `crates/shared` | `Models::Optional`, `Omittable`, `RequiredNullable` (identical shared type definitions) |
| `crates/PublicCommon` | `CommonPublicTypes`, `DataPublic1Types` |
| `crates/PublicRealtime` | `LivePublic1Types`, `RealtimePublic1Types`, `RealtimePublic2Types` |
| `crates/PublicResponseOne` | `ResponsePublic1Types` |
| `crates/PublicResponseTwo` | `ResponsePublic2Types` |
| `crates/PublicResponseThree` | `ResponsePublic3Types` |

Consumers continue to use `openai-rust` (or a workspace path to the root) and need not depend on internal packages directly. The internal package versions are independent of the SDK patch version. Public imports, serialization, missing/null behavior and generated type contracts remain unchanged. Rust's implementation-dependent `type_name` strings and compilation units are not a stable public API.

All internal package manifests have exact versioned path dependencies, repository metadata and copies of the same LICENSE and NOTICE. Local packaging is distinct from publication: no package registry upload occurs. For any later registry publication, the shared crate and model crates must be published before the SDK package; publishing the complete set requires registry authorization and available package names. The root's git/path consumer does not need registry-published internal crates.

From the repository root, use `cargo check --offline --locked --workspace`, `cargo fmt --all --check`, `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`, and `cargo test --offline --locked --workspace`. A bounded machine can use process-only `CARGO_BUILD_JOBS=1` and debug-info level 0 for development/test profiles without changing assertions. See [typed model cohort audit](TypedPublicModels.md). `cargo package --workspace --offline --no-verify` checks offline archive construction; it does not itself verify registry code compilation or publish anything.

Independent consumer verification in the Git checkout is intentionally a separate Cargo workspace with only the root SDK as a model dependency. Run `cargo test --offline --locked --manifest-path tests/WorkspaceConsumer/Cargo.toml` (optionally set `CARGO_TARGET_DIR` to the root's ignored target directory to reuse builds). It uses public module codecs, compile-time shared-field assignments and a real loopback prepared-route decode. Refresh the fixture lock with `cargo update --workspace --offline --manifest-path tests/WorkspaceConsumer/Cargo.toml` after changing the SDK version; the fixture path dependency follows the checkout.

## Verified refactor evidence

All eight moved generated Rust modules are byte-identical to v0.13.0. All 603 affected source-qualified mapping rows were relocated without a status change, and all eight deterministic generation checks and the complete parity ledger pass. There are no new indexed route, helper, public model, or whole-definition claims. Every one of the 170 locked external registry package/version/checksum identities is unchanged.

The Windows one-job cold workspace check completed in 7m27s; all-target strict Clippy completed in 7m20s, and 2,174 native regressions plus 3 documentation tests passed in 19m15s. A separate locked path consumer passed all 12 native cases, including shared field type assignments and an actual loopback Conversations decode through the public SDK. The prior v0.13.0 all-target lint was 8m20s and native gate about 20 minutes, but cache states differ; these are observations, not a controlled speed benchmark. A root-only code change can now reuse the independently compiled model crates. In a sampled final root checker process, working set was about 1.57 GB; this is not a whole-run peak-memory benchmark.

All seven Cargo package archives built and verified through actual `cargo package --workspace --offline --locked --allow-dirty` in 5m56s. Cargo compiled the root archive against the six internal packages in its temporary local staged registry. Archive inspection verified identical LICENSE/NOTICE, exact relocated model bytes, normalized internal dependency versions and absence of ignored local inputs or private manifest paths. No crates.io publication, registry name-availability or remote registry build is asserted. The final documentation records this completed local verification; final archived code and manifest members remain byte-identical to the compiled packages.