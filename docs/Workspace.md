# Workspace organization

The Cargo package `openai-rust` remains the public SDK, with library name `openai`. Resource and transport code stays in the root crate. The twelve strict source-qualified model modules are compiled separately to bound compiler peak work and avoid rebuilding unrelated generated models after transport changes.

| Internal package directory | Public SDK re-exports |
| --- | --- |
| `crates/shared` | `Models::Optional`, `Omittable`, `RequiredNullable` (identical shared type definitions) |
| `crates/PublicCommon` | `CommonPublicTypes`, `DataPublic1Types` |
| `crates/PublicRealtime` | `LivePublic1Types`, `RealtimePublic1Types`, `RealtimePublic2Types` |
| `crates/PublicResponseOne` | `ResponsePublic1Types` |
| `crates/PublicResponseTwo` | `ResponsePublic2Types` |
| `crates/PublicResponseThree` | `ResponsePublic3Types` |
| `crates/PublicBetaOne` | `BetaPublic1Types`, `BetaPublic4Types` |
| `crates/PublicBetaTwo` | `BetaPublic2Types` |
| `crates/PublicBetaThree` | `BetaPublic3Types` |

Consumers continue to use `openai-rust` (or a workspace path to the root) and need not depend on internal packages directly. The internal package versions are independent of the SDK version. In v0.14.0 the Common and first Responses internal packages increment to 0.2.0 for the inherited-field change; other existing model crates remain 0.1.0, and the new Beta package starts at 0.1.0. Existing public import paths and shared field type identities remain stable. In SDK v0.17.0, the Common model package increments to 0.3.0 for the corrected grader-run metadata record and required aliases; consumers of the formerly incorrect string-map field now receive the actual nested model. The Common and first Responses generated records gain the pinned inherited optional non-null wire field correction; the new Beta modules use the same shared field-presence implementation. In v0.15.0, both new Beta packages start at 0.1.0; existing internal package versions are unchanged. Rust's implementation-dependent `type_name` strings and compilation units are not a stable public API.

All internal package manifests have exact versioned path dependencies, repository metadata and copies of the same LICENSE and NOTICE. Local packaging is distinct from publication: no package registry upload occurs. For any later registry publication, the shared crate and model crates must be published before the SDK package; publishing the complete set requires registry authorization and available package names. The root's git/path consumer does not need registry-published internal crates.

From the repository root, use `cargo check --offline --locked --workspace`, `cargo fmt --all --check`, `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`, and `cargo test --offline --locked --workspace`. A bounded machine can use process-only `CARGO_BUILD_JOBS=1` and debug-info level 0 for development/test profiles without changing assertions. See [typed model cohort audit](TypedPublicModels.md). `cargo package --workspace --offline --no-verify` checks offline archive construction; it does not itself verify registry code compilation or publish anything.

Independent consumer verification in the Git checkout is intentionally a separate Cargo workspace with only the root SDK as a model dependency. Run `cargo test --offline --locked --manifest-path tests/WorkspaceConsumer/Cargo.toml` (optionally set `CARGO_TARGET_DIR` to the root's ignored target directory to reuse builds). It uses public module codecs, compile-time shared-field assignments and a real loopback prepared-route decode. Refresh the fixture lock with `cargo update --workspace --offline --manifest-path tests/WorkspaceConsumer/Cargo.toml` after changing the SDK version; the fixture path dependency follows the checkout.

## Verified v0.13.1 refactor evidence

All eight moved generated Rust modules are byte-identical to v0.13.0. All 603 affected source-qualified mapping rows were relocated without a status change, and all eight deterministic generation checks and the complete parity ledger pass. There are no new indexed route, helper, public model, or whole-definition claims. Every one of the 170 locked external registry package/version/checksum identities is unchanged.

The Windows one-job cold workspace check completed in 7m27s; all-target strict Clippy completed in 7m20s, and 2,174 native regressions plus 3 documentation tests passed in 19m15s. A separate locked path consumer passed all 12 native cases, including shared field type assignments and an actual loopback Conversations decode through the public SDK. The prior v0.13.0 all-target lint was 8m20s and native gate about 20 minutes, but cache states differ; these are observations, not a controlled speed benchmark. A root-only code change can now reuse the independently compiled model crates. In a sampled final root checker process, working set was about 1.57 GB; this is not a whole-run peak-memory benchmark.

All seven Cargo package archives built and verified through actual `cargo package --workspace --offline --locked --allow-dirty` in 5m56s. Cargo compiled the root archive against the six internal packages in its temporary local staged registry. Archive inspection verified identical LICENSE/NOTICE, exact relocated model bytes, normalized internal dependency versions and absence of ignored local inputs or private manifest paths. No crates.io publication, registry name-availability or remote registry build is asserted. The final documentation records this completed local verification; final archived code and manifest members remain byte-identical to the compiled packages.

## Verified v0.14.0 extension

The two new Beta cohorts add 189 source-qualified public reference mappings. Functional TypedDict inherited reserved-key fields are corrected in six existing and two new records, with exact missing/null/wrong-type fixtures. All ten deterministic cohort generation checks and final pinned source/fixture ledger validation pass. No external locked registry identity changes (170).

The Windows one-job offline locked all-target workspace check took 7m25s, strict Clippy 6m47s and the full native test build 9m35s. 2,461/2,461 native test cases (50 suites) and 3/3 documentation compile tests passed, preceded by 529/529 focused candidate cases. A separate consumer with only the root SDK as a model dependency passed strict lint/fmt and 14/14 native public-entrypoint fixtures, including both new Beta module codecs, shared field identities and loopback decoding. These are observed gate results, not controlled performance measurements. All frozen source/manifest hashes remained unchanged through both native gates.

All eight local archives compiled and verified through actual `cargo package --workspace --offline --locked --allow-dirty` in 5m09s. The root archive compiled against seven internal packages in the temporary staged local registry; the exact archive audit checks normalized dependency versions, every archived source member, LICENSE/NOTICE, all 170 external registry identities, and excludes private/local build inputs. Final packaging after recording this result and normalizing the terminal newlines of two source-audit scripts preserves all compiled Rust code and manifest bytes; the two script ASTs and regenerated source fixtures are unchanged. This is not a crates.io publication or external registry availability assertion.
## v0.15.0 verification

The two further internal Beta packages complete the twelve audited strict model cohorts across ten local workspace packages, without new external registry dependency identities (170). Exact native focused results were 298/298, followed by 2,717/2,717 native tests and 3/3 documentation compile tests, and 16/16 independent public consumer tests. One-job Windows offline all-target check took 5m 53s, strict Clippy 5m 25s, full native tests 8m 53s, and all ten verified local package archives 5m 3s; these are observed elapsed gate times, not controlled benchmarks. The local Cargo staged registry compiles the root against the internal packages. The archive verifier records exact normalized dependency versions, local members and locked external registry identities, and excludes private/local build inputs. No crates.io publication or public registry availability claim.
