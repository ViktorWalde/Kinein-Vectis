# Static analysis and supply chain

Owner: how Clippy and rustfmt run, the policy that admits a dependency, the inventory of what the
project takes from outside, and the checks that need a nightly toolchain. The lint levels are in
the [code standard](code-standard.md); the toolchain and the lock file, in
[toolchain and build](toolchain-and-build.md).

State on 2026-12-10: no crate and no dependency exist. `clippy.toml`, `rustfmt.toml` and
`deny.toml` are in the repository and are the truth for what they hold, and the tools of the checks
are in the [toolchain image](../decisions/ADR-0003-one-toolchain-image.md). Each check enters the
CI with the trigger it names ([gates](gates.md#the-ci)); each list of `disallowed_methods` is a
**proposal** for the maintainer's approval. The policy of adoption holds.

## Clippy

- **It runs** as `cargo clippy --workspace --all-targets --locked`, so the tests are checked like
  the product (NFR-QUA-02), with the toolchain of `rust-toolchain.toml`.
- **Where its configuration is found.** Clippy looks in `CLIPPY_CONF_DIR`, then in
  `CARGO_MANIFEST_DIR`, then in the current directory, and "will walk up the directory tree,
  searching each parent directory until it finds one" ([configuration][clippy-config]). So the
  `clippy.toml` of the root serves every member that has none, and a member's own file replaces
  it for that crate.
- **`disallowed_methods` puts a system call in its place.** The lint is at `forbid`, so no crate
  turns it off with an `#[expect]` ([lint levels](code-standard.md#lint-levels)). The root file
  holds every list; the crate a list allows has its own `clippy.toml`, with the other lists and
  without that one:

| List | Functions | Allowed in | State |
| --- | --- | --- | --- |
| Process creation (FM-06) | `std::process::Command::new`, `CommandExt::exec`, `CommandExt::pre_exec` | `sys-process` | Approved ([building blocks](../architecture/building-blocks.md#what-enforces-each-rule)), to be measured |
| Threads | `std::thread::spawn`, `std::thread::Builder::spawn`, `std::thread::scope` | `rt` | **Proposal**, with P07 |

- **A list is a gate,** so it enters only with its effectiveness measured by the method of the
  [gates](gates.md#the-method): a corpus with the call by its path, through a `use` alias, by
  method syntax, through a re-export and through a function pointer, each of which must fail; an
  `#[expect]` over the call, which must fail; and the allowed crate, which must pass.
- **A lint sees only the project's own code.** A dependency that creates a process or a thread
  is refused at adoption, or its use goes through the launcher or `rt`
  ([processes and trust](../architecture/processes-and-trust.md#the-launcher)).

## rustfmt

- **It runs** as `cargo fmt --all --check` in the CI; a difference fails the build.
- **A `rustfmt.toml` at the root** holds `edition = "2024"` and `style_edition = "2024"`, and
  nothing else: `max_width` stays at its default, 100, the width of the
  [comments](code-standard.md#comments). "When running `cargo fmt`, the `edition` is automatically
  read from the `Cargo.toml` file. However, when running `rustfmt` directly, the `edition` defaults
  to 2015", and the style edition likewise; the README recommends setting both in `rustfmt.toml`
  ([rustfmt][rustfmt]). A tool that formats one file by running `rustfmt` directly then matches
  the CI.

## The dependency policy

A dependency enters one at a time, with the maintainer's approval
([constraints](../product/constraints.md#technical-constraints)), after these checks, written in the
commit that adds it:

1. **The need:** neither `std` nor an approved dependency covers it.
2. **The license** of the crate and of every crate it pulls in allows the distribution of the whole
   under `AGPL-3.0-only`. Where a crate offers several licenses, the commit names the one taken.
3. **What runs at build time:** "Just before a package is built, Cargo will compile a build script
   into an executable [...] It will then run the script, which may perform any number of tasks"
   ([build scripts][build-scripts]); a procedural macro runs inside the compiler. Both are read
   before adoption
   ([threat model](../architecture/threat-model.md#the-build-and-the-shipped-binary)).
4. **`unsafe`, C code and system calls:** how much of each, and who tests it
   ([SD-11](silent-defects.md#unsafe-and-foreign-code)).
5. **Processes, threads and the network:** none, or only through the launcher and `rt`; a
   connection only after a gesture of the person (NFR-SEC-03).
6. **The cost:** the crates it pulls in, its last release and its maintainers, from the crates.io
   API on the date of the commit.

After adoption:

- **The version** is pinned by `Cargo.lock` and named once in `[workspace.dependencies]`.
- **Only the crates.io registry;** no dependency from a git repository or a path outside the
  workspace (the `[sources]` table of `deny.toml`).
- **An update is a commit of its own,** with the diff of `Cargo.lock` read and the suite green.

## The inventory

What the project takes from outside, once adopted or decided. The versions and licenses of the
crates were read in the crates.io API on 2026-12-05; the tools of the image are downloaded with a
fixed version and SHA-256 (`container/Containerfile`).

| Component | Version read | License | Use | State |
| --- | --- | --- | --- | --- |
| `slint` | 1.19.1 | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | The frontend toolkit | Decided ([ADR-0001](../decisions/ADR-0001-rust-and-slint.md)); the offer taken is chosen at adoption ([constraints](../product/constraints.md#technical-constraints)) |
| `tree-sitter` | 0.27.2 | MIT | Highlighting in the core | Named by FR-ED-03; adopted with the `editor` crate |
| `tree-sitter-rust` | 0.24.2 | MIT | The Rust grammar | Same |
| Noto Sans, weights 400, 600 and 700 | Fixed when the files enter | `OFL-1.1` | The font of the interface, embedded | The maintainer's decision of 2026-12-05 ([type](../frontend/visual-language.md#type)) |
| `proptest` | 1.12.0 | `MIT OR Apache-2.0` | The property tests | The maintainer's decision of 2026-12-10 (P16); a dev-dependency, adopted by [the policy](#the-dependency-policy) with the first property test |
| `loom` | 0.7.3 | MIT | Forced interleavings of threads | Only if P07 shares state between threads (P16) |
| `cargo-mutants` | 27.1.0 | MIT | Code no test fails on | A tool in the toolchain image, the maintainer's decision of 2026-12-10 (P16) |
| `cargo-deny` | 0.22.3 | `MIT OR Apache-2.0` | [The check of the dependency graph](#the-check-of-the-dependency-graph) | A tool in the toolchain image, the maintainer's decision of 2026-12-10 (P19) |
| `cargo-fuzz` | 0.13.2 | `MIT OR Apache-2.0` | Fuzzing | A tool in the toolchain image, the maintainer's decision of 2026-12-10 (P09, P16) |
| The nightly toolchain, with Miri and rust-src | `nightly-2026-12-09` | `MIT OR Apache-2.0` | [The checks that need it](#the-checks-that-need-a-nightly-toolchain) | In the toolchain image, the maintainer's decision of 2026-12-10 (P09) |

Pending, each with its recommendation in the [pending decisions](../risks/pending-decisions.md):
the JSON crate (P10), the LSP client (P11) and the system calls `std` lacks (P17). rust-analyzer
and Cargo are tools the IDE runs for the person, not dependencies: they belong to
[processes and trust](../architecture/processes-and-trust.md).

## The check of the dependency graph

`cargo deny check` runs the four checks in the CI on `Cargo.lock`, configured by `deny.toml` at the
root (the maintainer's decision of 2026-12-10, P19). Its job enters with the first crate: Cargo
reads no workspace without a member, and `cargo clippy` there exits with status 101 (measured on
2026-12-10 with Cargo 1.100.1). The crates of the workspace declare `publish = false`, so
`[licenses.private]` keeps their own license out of the check: without the flag, the check rejects
the first crate, "license is not explicitly allowed", and exits with status 4 (measured on
2026-12-10 with cargo-deny 0.22.3, in a scratch workspace of one member). The allowed list of
licenses starts empty; a license enters it with the adoption of the dependency that needs it
(check 2 of [the policy](#the-dependency-policy)):

| Check | What it rejects |
| --- | --- |
| Licenses | A crate whose license is not on the allowed list: "every crate you use has license terms you find acceptable" ([cargo-deny][deny]) |
| Advisories | A crate with an advisory: "detect issues for crates by looking in an advisory database" |
| Bans | A crate refused by name, and two versions of one crate: "detect and handle multiple versions of the same crate" |
| Sources | A crate from a source other than crates.io: "crates only come from sources you trust" |

An accepted advisory or a second version is the maintainer's decision, with its reason in the
configuration of the check.

## The checks that need a nightly toolchain

They run in a CI job of their own on `$VECTIS_NIGHTLY`, the nightly toolchain of the image
([toolchain and build](toolchain-and-build.md#the-toolchain)), and never build the product (the
maintainer's decision of 2026-12-10, P09; NFR-QUA-04). The job enters with the first `unsafe`
block or the first parser of external input, whichever comes first.

| Check | What it finds | Where it runs |
| --- | --- | --- |
| Miri | "an Undefined Behavior detection tool for Rust", which can "detect unsafe code that fails to uphold its safety requirements" ([Miri][miri]) | The tests of each crate with `unsafe` (P08, P17), with the sysroot built in the image (`MIRI_SYSROOT`), so a run needs no network. It cannot follow C code: the program "has no access to most platform-specific APIs or FFI" |
| AddressSanitizer | Memory errors at run time, `-Zsanitizer=address`, supported on `x86_64-unknown-linux-gnu` ([sanitizer][sanitizer]) | The fuzz targets, including the one over tree-sitter, whose C runtime Miri cannot run |
| Fuzzing | Crashes and broken invariants on input the fuzzer mutates, with `cargo-fuzz`. It runs with `--target x86_64-unknown-linux-gnu`: its musl binary defaults to its own target, where the sanitizer fails with "sanitizer is incompatible with statically linked libc" (measured on 2026-12-10) | One target per parser of external input ([threat model](../architecture/threat-model.md#the-workspace-and-the-core)): the messages of the contract, the content of a file, the output of each tool, the use of tree-sitter. The corpus is versioned; the CI runs a short round |

## NOT VERIFIED

- Whether `disallowed_methods` rejects each route of the corpus above: measured when the first list
  is configured.
- Whether AddressSanitizer instruments the C runtime of tree-sitter when its build script compiles
  it: that depends on the flags the build script passes.
- How long a fuzzing round in the CI must run to find anything: measured with the first target.

[clippy-config]: https://doc.rust-lang.org/clippy/configuration.html
[rustfmt]: https://github.com/rust-lang/rustfmt/blob/main/README.md
[build-scripts]: https://doc.rust-lang.org/cargo/reference/build-scripts.html
[deny]: https://github.com/EmbarkStudios/cargo-deny/blob/main/README.md
[miri]: https://github.com/rust-lang/miri/blob/master/README.md
[sanitizer]: https://doc.rust-lang.org/beta/unstable-book/compiler-flags/sanitizer.html
