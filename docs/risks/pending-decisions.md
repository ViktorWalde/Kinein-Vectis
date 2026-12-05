# Pending decisions

Owner: what is still the maintainer's decision, with the recommendation and the file that becomes
the owner once the decision is made. A decision that is made leaves this list and goes to its owner,
with the date; a number is never reused.

State on 2026-12-05. Every version, license and date of a crate below was read from the crates.io
API on that day; every quotation was read on that day from the source it links.

## Product and process

| # | Decision | Recommendation | Owner afterwards |
| --- | --- | --- | --- |
| P01 | The license of the algorithms library, the code of the differentiator (tool setup, embedded work, the semantic analysis): `AGPL-3.0-only` like the rest, or LGPL-3.0, MPL-2.0 or Apache-2.0 | None: it is the maintainer's choice. What bears on it: the DCO certifies the right to submit a contribution and transfers no copyright ([DCO.txt](../../DCO.txt)), so a later change of license over code of other authors needs their consent; today every commit is the maintainer's (`git log`, 2026-12-05). Deciding before the first contribution of another author keeps the choice free. This is a reading of the texts, not legal advice | A new ADR |
| P02 | The value of NFR-PERF-01: the largest growth of time from 20,000 to 40,000 lines | 2.5 times: twice the input is linear, and the rest is a margin for the variation of the machine. **Hypothesis** until that variation is measured on the machine of reference | [Quality requirements](../requirements/quality.md#editing-and-performance) |
| P03 | The order of the first milestones and the done criterion of each | The order of the base below, with the done criterion of each step written before its code | [Definition of done](../engineering/definition-of-done.md) |
| P15 | The language of the interface text, and its translation | English only, with every visible string marked with `@tr()` from the first view, so a translation later changes no view: Slint marks a translatable string with `@tr()` and loads translations with gettext or bundles them in the executable ([translations][slint-tr]; the documentation of the next, unreleased version) | [Vision and scope](../product/vision-and-scope.md#scope); [code standard](../engineering/code-standard.md) |

### The order of the base (P03)

```mermaid
flowchart LR
    S1["1. base, sys-fs, codec<br/>after P10"] --> S2["2. rt, protocol, app<br/>ping and initialization<br/>after P04 and P07"]
    S2 --> S3["3. storage, sys-io,<br/>sys-process, launch<br/>after P17"]
    S3 --> S4["4. workspace,<br/>then the rest of N0"]
```

1. `base`, `sys-fs` and `codec` ([building blocks](../architecture/building-blocks.md#the-crates)),
   after the JSON crate (P10).
2. `rt` and `protocol`, designed after P04 and P07, with `app` answering only the ping and the
   initialization. The test client of the contract drives the core from the wire to
   the domain, and the CI and the gates run from this step on.
3. `storage`, `sys-io`, `sys-process` and `launch`, after P17, with the hostile project test
   ([processes and trust](../architecture/processes-and-trust.md#the-hostile-project)).
4. `workspace`, and then the rest of N0, one capability at a time.

Each crate is born with its first code, never empty.

## The contract and the editor

| # | Decision | Recommendation | Owner afterwards |
| --- | --- | --- | --- |
| P04 | The contract between the UI and the core, by ADR, before the `protocol` crate: the framing, the methods, the single source of the shapes, the protocol version, what a side does with another version, and whether a command-line client connects | Not written yet: it follows a study of the reference implementations, each with its version and source. What holds whatever the ADR decides is in [contract](../architecture/contract.md#the-contract) | A new ADR and [contract](../architecture/contract.md) |
| P05 | The editing protocol, part of P04, by ADR, before the `editor` crate | Deltas in the order typed, in line and byte column ([text and positions](../architecture/text-and-positions.md#between-the-ui-and-the-core)); versions numbered by the core; a proposal applied only on its base version; after a crash of the core, the frontend replays the deltas the draft lacks. A divergence is detected from the base version of each delta and proposal, not from a hash of the whole text in each acknowledgment, which would cost the whole file at every keystroke (FM-03); a check of the whole text only where the work already costs the whole file, such as a save (**hypothesis**) | A new ADR and [editing](../architecture/editing.md#an-edit) |
| P06 | The editor component of the frontend | Measure before choosing, by step 1 of the [acceptance](../architecture/editing.md#acceptance): the component alone. As read on 2026-12-05, the Slint `TextEdit` hands an edit over with the whole text (`edited(string)`), and the documentation states no color per range ([editing](../architecture/editing.md#the-component)), which are two of the criteria. The candidates are a component built on the text elements of Slint and a component from outside Slint, each with input methods and accessibility at least those of the ready component (NFR-EDIT-02) | [Editing](../architecture/editing.md#the-component) |

## The design of the core

| # | Decision | Recommendation | Owner afterwards |
| --- | --- | --- | --- |
| P07 | The execution model of `rt`: threads of the system with channels, or an asynchronous runtime | Not written yet: it follows a study of the reference implementations, each with its version and source. Any model meets E1 to E10 ([execution](../architecture/execution.md#invariants)). What bears on it: `std` brings threads, scoped threads and channels with no dependency; an asynchronous runtime is a dependency, with its approval and its license ([supply chain](../engineering/static-analysis-and-supply-chain.md)) | [Execution](../architecture/execution.md) |
| P08 | The safety profile of the code: `unsafe`, the panic strategy, the overflow checks and the debug assertions in release | (1) `unsafe_code` forbidden by the lint levels of the workspace, and a crate that needs it named by an ADR (NFR-QUA-05). (2) `panic = "abort"` in the profiles of the binaries, with a panic hook that records the cause: the hook "is invoked when a thread panics, but before the panic runtime is invoked" ([set_hook][set-hook]), so it runs under either strategy; the test runs the core binary as a child, since "the rustc test harness currently requires unwind behavior" ([profiles][profiles]; E5). (3) `overflow-checks = true` in release, whose default is `false`: with them "a panic will occur on overflow" ([profiles][profiles]); its cost measured at the four sizes. (4) `debug-assertions` off in release, the Cargo default: an invariant that guards data or security uses `assert!`, which is "always checked in both debug and release builds, and cannot be disabled" ([assert][assert]); `debug_assert!` keeps only the costly checks | [Code standard](../engineering/code-standard.md); [toolchain and build](../engineering/toolchain-and-build.md) |
| P17 | The crate for the system calls stable `std` lacks: a signal to a process group, `SIGINT` and `SIGTERM` (E8), the pseudo-terminal (FR-TERM-01), the `O_NOFOLLOW` flag ([persistence](../architecture/persistence.md#writing-rules)) | `rustix` 1.1.6 (`Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`), whose API is safe: `kill_process_group` ("Sends a signal to all processes in a process group"), `openpt`, `grantpt`, `unlockpt`, `ptsname`, `ioctl_tiocsctty` and the open flags ([rustix][rustix]). `std` covers the rest: `CommandExt::process_group` is stable since 1.64.0, and `OpenOptionsExt::custom_flags` takes `O_NOFOLLOW` ([CommandExt][cmdext]; [OpenOptionsExt][openext]; std 1.100.1). One part has no safe form: making the pseudo-terminal the controlling terminal of the shell runs `setsid` and `TIOCSCTTY` in the child before `exec`, which needs `CommandExt::pre_exec`, an `unsafe fn`; `CommandExt::setsid` is nightly-only (#105376). So the crate that starts a terminal is the first candidate for the ADR of NFR-QUA-05 (P08). Alternatives: `nix` 0.32.0 (MIT); `libc` 0.2.191 (`MIT OR Apache-2.0`), raw bindings whose functions are `unsafe`; `portable-pty` 0.9.0 (MIT), which keeps that `unsafe` in the dependency | [Building blocks](../architecture/building-blocks.md#the-crates) |

## Dependencies and tools

| # | Decision | Recommendation | Owner afterwards |
| --- | --- | --- | --- |
| P09 | The nightly toolchain for the checks that need it: Miri, the sanitizers, fuzzing | A CI job of its own on a pinned nightly, never for a build of the product (NFR-QUA-04): Miri installs on nightly (`rustup +nightly component add miri`, [Miri][miri]); a sanitizer is a `-Zsanitizer=` flag of the unstable book ([sanitizer][sanitizer]); cargo-fuzz "requires the nightly compiler since it uses the `-Z` compiler flag" ([setup][fuzz-setup]). Miri runs on the crates with `unsafe` (P08, P17); fuzzing covers each parser of external input ([threat model](../architecture/threat-model.md)) | [Toolchain and build](../engineering/toolchain-and-build.md); [gates](../engineering/gates.md) |
| P10 | The JSON crate of `codec` | `serde_json` 1.0.154 (`MIT OR Apache-2.0`): its deserializer has a recursion limit, 128 levels in its source (`remaining_depth: 128`, `src/de.rs` on `master`), which only the `unbounded_depth` feature turns off ([Deserializer][serde-de]). The project never enables that feature, and the fuzz target of each input proves the depth criterion of the [threat model](../architecture/threat-model.md#the-workspace-and-the-core) | [Building blocks](../architecture/building-blocks.md#the-crates); [supply chain](../engineering/static-analysis-and-supply-chain.md) |
| P11 | The crate of the LSP client | Chosen by a measured trial when the `lsp` crate starts. The candidates: `lsp-types` 0.97.0 (MIT), the types alone, last released on 2024-06-04; `lsp-server` 0.10.0 (`MIT OR Apache-2.0`), a "Generic LSP server scaffold" from rust-analyzer; `async-lsp` 0.2.4 (`MIT OR Apache-2.0`), built on tower, so it depends on P07; `tower-lsp` 0.20.0 (`MIT OR Apache-2.0`), last released on 2023-08-11. **Hypothesis:** the types from a crate and the framing in `codec`, with the server started by the launcher | [Building blocks](../architecture/building-blocks.md#the-crates); [failures](../architecture/failures.md#the-lsp-session) |
| P16 | The test tools | `proptest` 1.12.0 (`MIT OR Apache-2.0`) for the property tests (FR-ED-01); `cargo-mutants` 27.1.0 (MIT) to find code no test fails on, beside the mutant written with each test of a rule; `cargo-fuzz` 0.13.2 (`MIT OR Apache-2.0`), with P09; `loom` 0.7.3 (MIT) only if P07 shares state between threads, since E3 has them exchange messages. `cargo-mutants` and `cargo-fuzz` are tools, not linked into the product | [Test strategy](../engineering/test-strategy.md); [supply chain](../engineering/static-analysis-and-supply-chain.md) |
| P18 | The measure of the complexity of a function, which [building blocks](../architecture/building-blocks.md#inside-a-crate-file-roles) names as Clippy's cognitive complexity | Not `cognitive_complexity`: Clippy states that "The true Cognitive Complexity of a method is not something we can calculate using modern technology", and keeps the lint in the restriction group "so as to not mislead users into using this lint as a measurement tool" ([cognitive_complexity][cognitive]). No lint of complexity before there is code: review judges a function by its responsibility. `excessive_nesting`, of the complexity group, "will only trigger if a maximum nesting level is defined in the clippy.toml file" ([excessive_nesting][nesting]); whether it earns a threshold, and which, is decided on measured code. Building blocks changes with the decision | [Code standard](../engineering/code-standard.md#lint-levels); [building blocks](../architecture/building-blocks.md#inside-a-crate-file-roles) |
| P19 | The check of the dependency graph: licenses, advisories, banned or duplicated crates, sources | `cargo-deny` 0.22.3 (`MIT OR Apache-2.0`, released on 2026-12-03), one tool for the four checks ([cargo-deny][deny]); `cargo-audit` 0.23.0 (`Apache-2.0 OR MIT`) covers only the advisories: "Audit Cargo.lock for crates with security vulnerabilities". A tool, not linked into the product | [Static analysis](../engineering/static-analysis-and-supply-chain.md#the-check-of-the-dependency-graph) |

## Capabilities of N0 and N1

| # | Decision | Recommendation | Owner afterwards |
| --- | --- | --- | --- |
| P12 | The result of each test of `cargo test` (FR-BLD-01) | As rust-analyzer does: its test runner sets `RUSTC_BOOTSTRAP=1` and passes `-Z unstable-options --format=json` to the test binary (`crates/rust-analyzer/src/test_runner.rs`, lines 94 to 146, tag `2026-11-30`). The format is unstable: libtest accepts it "only ... on the nightly compiler with -Z unstable-options" (`library/test/src/cli.rs` of `rust-lang/rust`, on `master`). So the acceptance runs on the toolchain the CI pins, and a line that does not parse follows `MalformedOutput` ([failures](../architecture/failures.md#external-processes)) | [Functional requirements](../requirements/functional.md#n0-kinein-developed-in-kinein) |
| P13 | Downloading the dependencies of a trusted workspace (FR-CARGO-01, NFR-PRIV-01) | The grant of trust is the gesture: the grant says that Cargo will fetch the dependencies, and only then does `cargo metadata` run without `--offline`, since without `--no-deps` it fetches them ([cargo metadata][cargo-metadata]). A setting of the person passes `--offline`. **Hypothesis:** what RustRover fetches on a grant is not read | [Processes and trust](../architecture/processes-and-trust.md#the-workspace-and-its-trust) |
| P14 | Highlighting for the other file types of the repository (FR-ED-06): TOML, Markdown, YAML, Slint | Decided with N1, from the file types of the Kinein repository at that time, counted by extension; each type with a tree-sitter grammar, as Rust has (FR-ED-03), and a language server only by a requirement of its own | [Functional requirements](../requirements/functional.md#n1-the-daily-rust-work) |

[slint-tr]: https://docs.slint.dev/latest/docs/slint/guide/development/translations/
[set-hook]: https://doc.rust-lang.org/std/panic/fn.set_hook.html
[profiles]: https://doc.rust-lang.org/cargo/reference/profiles.html
[assert]: https://doc.rust-lang.org/std/macro.assert.html
[rustix]: https://docs.rs/rustix/1.1.6/rustix/
[cmdext]: https://doc.rust-lang.org/std/os/unix/process/trait.CommandExt.html
[openext]: https://doc.rust-lang.org/std/os/unix/fs/trait.OpenOptionsExt.html
[miri]: https://github.com/rust-lang/miri
[sanitizer]: https://doc.rust-lang.org/beta/unstable-book/compiler-flags/sanitizer.html
[fuzz-setup]: https://rust-fuzz.github.io/book/cargo-fuzz/setup.html
[serde-de]: https://docs.rs/serde_json/1.0.154/serde_json/struct.Deserializer.html
[cargo-metadata]: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
[cognitive]: https://clippy.rust-lang.org/master/index.html#cognitive_complexity
[nesting]: https://clippy.rust-lang.org/master/index.html#excessive_nesting
[deny]: https://github.com/EmbarkStudios/cargo-deny/blob/main/README.md
