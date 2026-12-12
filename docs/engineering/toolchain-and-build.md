# Toolchain and build

Owner: the toolchain pinned in the repository, the Cargo workspace, the build profiles, the
hardening of the binaries and the development box. The lint levels are in the
[code standard](code-standard.md); the tools that check the code, in
[static analysis](static-analysis.md), and its dependencies, in [supply chain](supply-chain.md).

State on 2026-12-11: `rust-toolchain.toml`, `.cargo/config.toml`, the root `Cargo.toml` and
`Cargo.lock` are in the repository and are the truth for what they hold
([rule 2](../README.md#rules-of-this-tree)). The profiles keep the defaults of Cargo until P08 is
decided, so the table of [the profiles](#the-profiles) is a **proposal**.

## The toolchain

- **One file pins it:** `rust-toolchain.toml` at the root, with `channel` set to an exact version
  (`<major.minor.patch>`, never `stable`), `components = ["clippy", "rustfmt"]` and
  `profile = "minimal"` ([toolchain file][rustup-file]). These files "are suitable to check in to
  source control", and then "`Cargo.lock` should probably be tracked too if the toolchain is pinned
  to a specific release".
- **What overrides it:** rustup chooses, in order, a `+toolchain` on the command line, the
  `RUSTUP_TOOLCHAIN` variable, a directory override, the toolchain file and the default toolchain
  ([overrides][rustup-overrides]). The CI and the measurements set none of the first three, so the
  file decides.
- **The version** of a new pin has as its candidate the stable toolchain installed on the
  [machine of reference](../product/constraints.md#the-machine-of-reference). A new version is a
  commit of its own, with the whole suite green and the performance measured at the four sizes
  ([definition of done](definition-of-done.md)), and a new
  [toolchain image](../decisions/ADR-0003-one-toolchain-image.md): the image holds only the
  version it was built with and refuses to download another.
- **`rust-version` equals the pinned version.** With resolver `"3"`, Cargo then prefers the
  dependency versions that support it: the resolver changes "the default for
  resolver.incompatible-rust-versions from allow to fallback" ([resolver][resolver]).
- **The product builds on stable (NFR-QUA-04).** "Feature attributes are only allowed on the
  nightly release channel" ([E0554][e0554]), and "Specifying options with -Z is only available on
  nightly" ([-Z][rustc-z]). A second toolchain, `nightly-2026-12-09`, serves only the checks
  that need it and never builds the product (the maintainer's decision of 2026-12-10, P09;
  [test strategy](test-strategy.md#the-checks-that-need-a-nightly-toolchain)).
  The toolchain image holds it and names it in `VECTIS_NIGHTLY`, so a check runs
  `cargo +"$VECTIS_NIGHTLY"`; a new date is a new image, as a new stable version is.

## The workspace

```mermaid
flowchart TD
    TC["rust-toolchain.toml<br/>exact version, clippy, rustfmt"] --> CARGO["cargo"]
    CFG[".cargo/config.toml<br/>build.warnings = deny"] --> CARGO
    ROOT["Cargo.toml (virtual)<br/>resolver 3, workspace.package,<br/>workspace.dependencies, workspace.lints"] --> CARGO
    LOCK["Cargo.lock<br/>committed, --locked"] --> CARGO
    CARGO --> MEMBERS["crates/&lt;crate&gt;, tools/&lt;tool&gt;<br/>inherit package, dependencies, lints"]
```

- **A virtual workspace at the root**, with the members in `crates/` and, from the first
  extension, in `extensions/`, and the tools of the project written in Rust in `tools/`
  ([directories](../architecture/building-blocks.md#the-directories)).
  `members` names them by glob, `crates/*` and `tools/*`, and `extensions/` joins the list with the
  first extension. With a list of names, a crate left out of it passes `cargo test --workspace`
  without one of its tests running; with the glob, a crate added there runs its tests, and fails
  `--locked` until `Cargo.lock` holds it. A directory there without a `Cargo.toml` fails with
  "failed to load manifest", and a file is ignored (measured on 2026-12-12 with Cargo 1.100.1, in a
  copy of the repository with a planted failing test).
  In a virtual workspace the resolver "should be specified in the [workspace] table"
  ([resolver][resolver]): `resolver = "3"`.
- **`[workspace.package]`** holds `version = "0.0.0"`, the edition, 2024 ("By default cargo new
  creates a manifest with the 2024 edition currently", [manifest][manifest]), `rust-version`,
  `license = "AGPL-3.0-only"` ([constraints](../product/constraints.md#technical-constraints)) and
  `publish = false`: no crate of the workspace is published, and the check of the dependency
  graph needs the flag ([supply chain](supply-chain.md#the-check-of-the-dependency-graph)). The
  version is set so that the flag is what keeps a member out of the check: a member with neither
  a version nor `publish` is unpublishable for Cargo (`"publish": []` in `cargo metadata`), and the
  check passes without the flag (measured on 2026-12-11 with Cargo 1.100.1 and cargo-deny 0.22.3).
- **`[workspace.dependencies]`** holds the one version of each dependency; a member names it with
  `workspace = true`.
- **`[workspace.lints]`** holds the levels of the [code standard](code-standard.md#lint-levels).
- **`Cargo.lock` is committed,** and every command of the CI and of a measurement passes
  `--locked`, which "Asserts that the exact same dependencies and versions are used as when the
  existing Cargo.lock file was originally generated", and fails when "The lock file is missing"
  ([cargo build][locked]).
- **`.cargo/config.toml`** holds `build.warnings = "deny"` (NFR-QUA-01) and no option that changes
  the code the compiler emits: those belong to the profiles. A warning of rustc, a Clippy finding
  at `warn` and the Cargo lint `missing_lints_inheritance` each fail `cargo build` or
  `cargo clippy` with "warnings are denied by `build.warnings` configuration" (measured on
  2026-12-05 with Cargo 1.100.1, in a scratch workspace with the lint levels of the
  [code standard](code-standard.md#lint-levels)).

## The profiles

| Setting | `dev` | `release` | Reason |
| --- | --- | --- | --- |
| `panic` | `"abort"` (**proposal**, P08) | `"abort"` (**proposal**, P08) | E5. "Tests, benchmarks, build scripts, and proc macros ignore the panic setting" ([profiles][profiles]), so the test of an abort runs the core binary as a child |
| `overflow-checks` | `true`, the default | `true` (**proposal**, P08); the default is `false` | SD-01 ([silent defects](silent-defects.md)); its cost measured at the four sizes |
| `debug-assertions` | `true`, the default | `false`, the default | `assert!` keeps the invariants that guard data or security (P08) |
| Every other setting | The default | The default | Changed only by a measurement that shows the need |

The release profile builds what ships and what the performance tests measure
([test strategy](test-strategy.md#performance)).

## The hardening

What rustc does when it builds for Linux on x86_64, from Table I of the rustc book's
[Exploit Mitigations][mitigations], read on 2026-12-05:

| Mitigation | Enabled by default | In the project |
| --- | --- | --- |
| Position-independent executable | Yes | Kept |
| Integer overflow checks | Only "when debug assertions are enabled" | Also in release (P08) |
| Non-executable memory regions | Yes | Kept |
| Stack clashing protection | Yes | Kept |
| Read-only relocations and immediate binding ("full RELRO") | Yes | Kept |
| Heap corruption protection | Yes, "via operating system default or specified allocator" | The system allocator |
| Stack smashing protection | No: `-Z stack-protector`, nightly | Off: it needs nightly (NFR-QUA-04) |
| Forward-edge control flow protection | No: `-Z sanitizer=cfi`, nightly | Off, for the same reason |
| Backward-edge control flow protection | No: `-Z sanitizer=shadow-call-stack,safestack`, nightly | Off, for the same reason |

The protections left off defend against memory corruption. Safe Rust rules it out only in the
project's own crates (NFR-QUA-05): the `unsafe` code of the dependencies and the C runtime of
tree-sitter stay exposed. A rustc flag would not reach that C, which the build script of its crate
compiles with the flags it chooses. Their defense is the reading at adoption, fuzzing and the
sanitizer
([test strategy](test-strategy.md#the-checks-that-need-a-nightly-toolchain)).

**Checked on the artifact** ([FM-17](../risks/failure-modes.md)): a test reads the ELF of the
binary its own run built and fails when the type of a position-independent executable, the
`GNU_RELRO` segment, immediate binding (`BIND_NOW`, as the rustc book checks it) or a
non-executable stack is missing (**proposal**: it enters with the first release binary, and its
ELF reader enters as a dev-dependency, approved with the test).

## The development box

A contributor builds, tests and checks in the Distrobox `vectis-dev`, made from the toolchain
image by the digest that `.github/workflows/ci.yml` names, so a local run has the toolchain and
the tools of the CI ([ADR-0003](../decisions/ADR-0003-one-toolchain-image.md)). From the root of
the repository:

```sh
image=$(grep -o 'ghcr\.io/[^ ]*@sha256:[0-9a-f]*' .github/workflows/ci.yml | sort -u)
distrobox create --name vectis-dev --image "$image"
distrobox enter vectis-dev
```

A new digest in `ci.yml` is a new box: `distrobox rm vectis-dev`, then the same commands. The
checks, from the root of the repository:

| Check | Command | Where |
| --- | --- | --- |
| The Cargo jobs of the [CI](gates.md#the-ci): fmt, then Clippy, `cargo check` with no test target, the tests in debug and release, `cargo deny` and the doctests on `$VECTIS_NIGHTLY` in parallel | `tools/ci-local.sh` | The host or the box; on the host it enters the box |
| The documents and the workflows | `markdownlint-cli2 "**/*.md"`; `typos`; `actionlint` | The box |
| The relative links and their anchors | `python3 -I -B tools/links.py` | The host or the box |

`tools/ci-local.sh` builds each job in a directory of its own under `/tmp`, removed at the end, and
exits with status 2 while the repository has no `Cargo.toml` or `VECTIS_NIGHTLY` is unset. Each job
runs in a session of its own, and an interruption stops every process of each job before the
directory is removed (measured on 2026-12-11: with Ctrl-C sent to the script 0.3 to 1.5 seconds into
the parallel jobs, ten times, no process of the run and no directory in `/tmp` is left). A job name
with no command fails. `tools/links.py` is a check for the contributor, not a gate of the CI: a gate
enters only with its effectiveness measured ([gates](gates.md#the-method)). Measured on 2026-12-10
with distrobox 1.8.2.5: `distrobox create --dry-run` accepts the command above; `tools/ci-local.sh`,
run on the host, passes on a scratch workspace with one member; `tools/links.py` finds no broken
link in the repository.

## Build scripts and procedural macros

A build script or a procedural macro of a dependency runs on the machine that builds the IDE
([threat model](../architecture/threat-model.md#the-build-and-the-shipped-binary)). Reading what it
runs is part of the adoption of the dependency
([supply chain](supply-chain.md#the-dependency-policy)).

## NOT VERIFIED

- That `tools/links.py` computes every anchor as GitHub does; it resolves every anchor this
  repository links to.
- The profiles and the hardening: the workspace has no binary target, so no binary of the project
  has been built.
- The flags the build script of the `tree-sitter` crate passes to the C compiler.
- The cost of `overflow-checks = true` in release.

[rustup-file]: https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file
[rustup-overrides]: https://rust-lang.github.io/rustup/overrides.html
[resolver]: https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions
[e0554]: https://doc.rust-lang.org/error_codes/E0554.html
[rustc-z]: https://doc.rust-lang.org/rustc/command-line-arguments.html#-z-set-unstable-options
[manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html#the-edition-field
[locked]: https://doc.rust-lang.org/cargo/commands/cargo-build.html#manifest-options
[profiles]: https://doc.rust-lang.org/cargo/reference/profiles.html#panic
[mitigations]: https://doc.rust-lang.org/rustc/exploit-mitigations.html
