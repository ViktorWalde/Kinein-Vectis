# Supply chain

Owner: the policy that admits a dependency, the inventory of what the project takes from outside,
and the check of the dependency graph. The toolchain and the lock file are in
[toolchain and build](toolchain-and-build.md); the threats a dependency brings, in the
[threat model](../architecture/threat-model.md#the-build-and-the-shipped-binary).

State on 2026-12-11: no dependency exists. `deny.toml` is in the repository and is the truth for
what it holds, and the tools of the checks are in the
[toolchain image](../decisions/ADR-0003-one-toolchain-image.md). The check enters the CI with the
trigger it names ([gates](gates.md#the-ci)). The policy of adoption holds.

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
crates were read in the crates.io API on 2026-12-05, those of `serde_json` and `rustix` on
2026-12-12; the tools of the image are downloaded with a fixed version and SHA-256
(`container/Containerfile`).

| Component | Version read | License | Use | State |
| --- | --- | --- | --- | --- |
| `slint` | 1.19.1 | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | The frontend toolkit | Decided ([ADR-0001](../decisions/ADR-0001-rust-and-slint.md)); the offer taken is chosen at adoption ([constraints](../product/constraints.md#technical-constraints)) |
| `tree-sitter` | 0.27.2 | MIT | Highlighting in the core | Named by FR-ED-03; adopted with the `editor` crate |
| `tree-sitter-rust` | 0.24.2 | MIT | The Rust grammar | Same |
| Noto Sans, weights 400, 600 and 700 | Fixed when the files enter | `OFL-1.1` | The font of the interface, embedded | The maintainer's decision of 2026-12-05 ([type](../frontend/visual-language.md#type)) |
| `serde_json` | 1.0.157 | `MIT OR Apache-2.0` | JSON in `codec` ([building blocks](../architecture/building-blocks.md#the-crates-from-outside)) | The maintainer's decision of 2026-12-12 (P10), adopted by [the policy](#the-dependency-policy) with the first code of `codec`. Measured on 2026-12-12 with Cargo 1.100.1 and cargo-deny 0.22.3, in a scratch crate: it brings `serde_core`, `itoa`, `memchr` and `zmij`, and with the `deny.toml` of the repository the graph passes with `MIT` allowed. The feature `derive` of `serde` adds six crates, `serde`, the procedural macro `serde_derive`, `syn` 3.0.10, `proc-macro2`, `quote` and `unicode-ident`, and the license of `unicode-ident` adds `Unicode-3.0`: it is decided with its own adoption. Read in their `build.rs`: the build scripts of `serde_core` and `zmij` run `rustc --version` |
| `rustix` | 1.1.6 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | The system calls stable `std` lacks ([building blocks](../architecture/building-blocks.md#the-crates-from-outside)) | The maintainer's decision of 2026-12-12 (P17), adopted by [the policy](#the-dependency-policy) with the first code of `sys-fs`. Measured on 2026-12-12 the same way: on `x86_64-unknown-linux-gnu` it brings `bitflags` and `linux-raw-sys`, and the graph passes with `MIT` allowed. Read in its `build.rs`: the build script runs `rustc` to probe the compiler. The alternatives, measured the same way: `libc` 0.2.191, whose `kill` and `posix_openpt` need `unsafe` in the caller (E0133); `nix` 0.32.0; `portable-pty` 0.9.0, which brings 17 crates, `nix` 0.28.0 among them |
| `proptest` | 1.12.0 | `MIT OR Apache-2.0` | The property tests | The maintainer's decision of 2026-12-10 (P16); a dev-dependency, adopted by [the policy](#the-dependency-policy) with the first property test |
| `loom` | 0.7.3 | MIT | Forced interleavings of threads | Only if P07 shares state between threads (P16) |
| `cargo-mutants` | 27.1.0 | MIT | Code no test fails on | A tool in the toolchain image, the maintainer's decision of 2026-12-10 (P16) |
| `cargo-deny` | 0.22.3 | `MIT OR Apache-2.0` | [The check of the dependency graph](#the-check-of-the-dependency-graph) | A tool in the toolchain image, the maintainer's decision of 2026-12-10 (P19) |
| `cargo-fuzz` | 0.13.2 | `MIT OR Apache-2.0` | Fuzzing | A tool in the toolchain image, the maintainer's decision of 2026-12-10 (P09, P16) |
| The nightly toolchain, with Miri and rust-src | `nightly-2026-12-09` | `MIT OR Apache-2.0` | [The checks that need it](test-strategy.md#the-checks-that-need-a-nightly-toolchain) | In the toolchain image, the maintainer's decision of 2026-12-10 (P09) |

Pending, with its recommendation in the [pending decisions](../risks/pending-decisions.md): the
LSP client (P11). rust-analyzer
and Cargo are tools the IDE runs for the person, not dependencies: they belong to
[processes and trust](../architecture/processes-and-trust.md).

## The check of the dependency graph

`cargo deny check` runs the four checks in the CI on `Cargo.lock`, configured by `deny.toml` at the
root (the maintainer's decision of 2026-12-10, P19), with `--locked`, which asserts "that
`Cargo.lock` will remain unchanged" (`cargo deny --help`, cargo-deny 0.22.3). Its job enters with
the first crate: Cargo reads no workspace without a member, and `cargo clippy` there exits with
status 101 (measured on 2026-12-10 with Cargo 1.100.1). The crates of the workspace declare
`publish = false`, so `[licenses.private]` keeps their own license out of the check: without the
flag, the check rejects the first crate, "license is not explicitly allowed", and exits with
status 4 (measured on 2026-12-10 with cargo-deny 0.22.3, in a scratch workspace of one member). The
allowed list of licenses starts empty; a license enters it with the adoption of the dependency that
needs it (check 2 of [the policy](#the-dependency-policy)):

| Check | What it rejects |
| --- | --- |
| Licenses | A crate whose license is not on the allowed list: "every crate you use has license terms you find acceptable" ([cargo-deny][deny]) |
| Advisories | A crate with an advisory: "detect issues for crates by looking in an advisory database" |
| Bans | A crate refused by name, and two versions of one crate: "detect and handle multiple versions of the same crate" |
| Sources | A crate from a source other than crates.io: "crates only come from sources you trust" |

An accepted advisory or a second version is the maintainer's decision, with its reason in the
configuration of the check.

[build-scripts]: https://doc.rust-lang.org/cargo/reference/build-scripts.html
[deny]: https://github.com/EmbarkStudios/cargo-deny/blob/main/README.md
