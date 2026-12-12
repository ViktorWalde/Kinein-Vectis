# Static analysis

Owner: how Clippy and rustfmt run over the code of the project. The lint levels are in the
[code standard](code-standard.md); what the project takes from outside, in
[supply chain](supply-chain.md); the checks that need a nightly toolchain, in the
[test strategy](test-strategy.md#the-checks-that-need-a-nightly-toolchain).

State on 2026-12-11: `base` is the one crate. `clippy.toml` and `rustfmt.toml` are in the
repository and are the truth for what they hold. Each check enters the CI with the trigger it names
([gates](gates.md#the-ci)); each list of `disallowed_methods` is a **proposal** for the
maintainer's approval.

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

## NOT VERIFIED

- Whether `disallowed_methods` rejects each route of the corpus above: measured when the first list
  is configured.

[clippy-config]: https://doc.rust-lang.org/clippy/configuration.html
[rustfmt]: https://github.com/rust-lang/rustfmt/blob/main/README.md
