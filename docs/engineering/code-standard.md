# Code standard

Owner: the Rust rules of the project, the comment standard, the form of a suppression and what
enforces each rule. The defects the compiler accepts, and the defense of each one, are in
[silent defects](silent-defects.md); how Clippy and rustfmt run is in
[static analysis](static-analysis.md).

State on 2026-12-11: the lint levels below are the maintainer's decision of 2026-12-11, and
`[workspace.lints]` of the root `Cargo.toml` holds them. The manifest, `.cargo/config.toml`,
`clippy.toml` and `rustfmt.toml` are the truth for what they hold
([rule 2](../README.md#rules-of-this-tree)); this page keeps the reason of each choice. Measured on
2026-12-10 with Clippy 0.1.100, in a scratch workspace with these levels and one member: Clippy
knows every lint named, and an `unwrap` outside a test, an `#[allow]` and a `println!` each fail
`cargo clippy` with status 101.

## Where each rule lives

| Rule | Lives in | Enforced by |
| --- | --- | --- |
| Lint levels of rustc and Clippy | `[workspace.lints]` of the root `Cargo.toml`; each member declares `[lints] workspace = true` | The compiler and Clippy, in every build and in the CI |
| Warnings fail the build | `build.warnings = "deny"` in the `.cargo/config.toml` of the repository | Cargo, locally and in the CI alike |
| Thresholds and disallowed methods | `clippy.toml` at the root, and one in the crate a list allows ([static analysis](static-analysis.md#clippy)) | Clippy |
| Layout of the code | `rustfmt.toml` at the root: the edition and the style edition, every other option at its default | `cargo fmt --check`, in the CI |
| Dependency direction and restricted crates | The manifests and the rank of each crate | The check of the crate graph ([building blocks](../architecture/building-blocks.md#what-enforces-each-rule)) |
| The fields of the header of a Rust file | This page, C6; their meaning in [file roles](../architecture/file-roles.md#what-each-file-declares) | The gate of file roles, when it is written |
| Every other rule on this page | This page | Review |

- **Warnings:** Cargo's `build.warnings = "deny"` makes Cargo "emit an error for a crate that has
  lint warnings", and only for local packages ([build.warnings][build-warnings]). A contributor's
  build fails where the CI fails (NFR-QUA-01).
- **A member that does not inherit** builds with the default levels: the workspace table is "lint
  configuration to be inherited by members of a workspace" ([workspace lints][ws-lints]). Cargo's
  own lint `missing_lints_inheritance`, a warning by default, reports a member with no `[lints]`
  table: "Many people mistakenly think that `workspace.lints` is implicitly inherited when it is
  not" ([Cargo lints][cargo-lints]).

## Lint levels

| Tool, group or lint | Level | Reason |
| --- | --- | --- |
| `unsafe_code`, a lint of rustc | `forbid` | NFR-QUA-05: `forbid` "can not be overridden to be anything lower than an error", short of `--cap-lints` ([forbid][forbid]). A crate an ADR names cannot lower a `forbid` it inherits, so how it states its own level is decided with that ADR (P08); the first candidate is the crate that starts a terminal ([building blocks](../architecture/building-blocks.md#the-crates-from-outside)) |
| `clippy::disallowed_methods` | `forbid` | A function in its place ([static analysis](static-analysis.md#clippy)): `forbid` "forbids changing the lint level afterwards" ([lint check attributes][expect]), so no crate turns the list off with an `#[expect]` |
| `clippy::all`: correctness, suspicious, style, complexity, perf | `deny`, priority -1 | The groups Clippy enables by default ([groups][clippy-groups]) |
| `clippy::pedantic` | `warn`, priority -1; denied by `build.warnings` | "lints which are rather strict or have occasional false positives": one of them is turned off in the manifest only with its reason |
| `clippy::nursery` | `allow` | "new lints that are still under development" |
| `clippy::restriction` | one lint at a time, below | It "should, *emphatically*, not be enabled as a whole" ([groups][clippy-groups]) |

Each group has priority -1, so a lint named alone overrides it: "The order of lints in the [lints]
is ignored, to have a lint override a group the priority field needs to be used"
([lint_groups_priority][groups-priority]). The restriction lints at `deny`, each for a defect of
[silent defects](silent-defects.md):

| Lint | Defect it rejects |
| --- | --- |
| `undocumented_unsafe_blocks`, `multiple_unsafe_ops_per_block` | An `unsafe` block without its invariant, or with several operations under one invariant (NFR-QUA-05) |
| `let_underscore_must_use`, `unused_result_ok`, `map_err_ignore` | An error discarded or stripped of its cause (SD-06) |
| `allow_attributes`, `allow_attributes_without_reason` | A suppression with no reason, or one that outlives its cause |
| `unwrap_used` (allowed in tests by `allow-unwrap-in-tests`) | A panic with no stated invariant (E5) |
| `print_stdout` | Text printed on the standard output of the core, which is the wire of the contract (SD-07) |
| `print_stderr`, `dbg_macro` | Debugging output left in the code: `dbg!` prints "to stderr" ([dbg][dbg]) |
| `exit`, `mem_forget` | Destructors skipped in silence (SD-04) |
| `string_slice` | Text sliced off a character boundary (SD-03) |
| `iter_over_hash_type` | An arbitrary order that reaches the output or a test (SD-09) |
| `todo`, `unimplemented` | Pending work left as a panic instead of a pending ID |

How much correct code `string_slice` and `iter_over_hash_type` reject is NOT VERIFIED; each is
measured on the first code that slices text or iterates over a hash type. One restriction lint at
`deny` keeps a form, not a defect: `self_named_module_files`, so the coordinator of a folder is its
`mod.rs`
([file roles](../architecture/file-roles.md#the-three-roles)). Measured on 2026-12-11 with Clippy
0.1.100: on a folder with `mod.rs` it reports nothing, and `mod_module_files`, its opposite,
reports "`mod.rs` files are not allowed".

**A glob import** (`use path::*`) is rejected outside a test module, so the gate of file roles
reads every use by name ([file roles](../architecture/file-roles.md#what-enforces-each-rule)).
`clippy::wildcard_imports` is in the pedantic group, and `warn-on-all-wildcard-imports = true` in
`clippy.toml` removes its exception for a module named `prelude`. Measured on 2026-12-11 with
Clippy 0.1.100: with only the pedantic group at `warn`, `use super::a::*` warns; without the key,
`use crate::prelude::*` passes, and with it, it warns, and so does `pub use super::a::*`;
`use super::*` inside `#[cfg(test)]` warns in neither case.

**The complexity of a function** is P18: Clippy states that `cognitive_complexity` does not measure
what its name says, and keeps it in the restriction group "so as to not mislead users into using
this lint as a measurement tool" ([cognitive_complexity][cognitive]).

## Rules only review catches

Types:

- **A value with a meaning in the domain has a type.** "Newtypes provide static distinctions" and
  "arguments convey meaning through types, not bool or Option" ([type safety][api-types]). A
  position carries its unit in its type and never crosses a crate as a bare integer
  ([text and positions](../architecture/text-and-positions.md#inside-the-core)).
- **Several outputs are a struct with named fields,** not a tuple.
- **A conversion that can lose a value** uses `TryFrom` and handles the failure; `as` only where no
  value is lost (the cast lints of the pedantic group).

Errors:

- **An expected failure is a `Result<T, E>`,** and `E` is an enum whose variants are the causes of
  [failures](../architecture/failures.md#rules-of-every-failure). A crate never returns an error
  whose cause the caller cannot match.
- **A panic is a broken invariant** (E5): `expect("<the invariant>")`, never `unwrap` outside
  tests. An invariant that guards data or security uses `assert!`; `debug_assert!` keeps only the
  costly checks (P08).
- **A result that must not be ignored** is a type or a function marked `#[must_use]`; `Result`
  already is ([std::result][result]).

Ownership, concurrency and resources:

- **One owner per piece of data;** threads exchange messages and live only in `rt`
  ([execution](../architecture/execution.md#invariants)).
- **No lock is held across a call** to code the holder does not control: a callback, a blocking
  send, a function of another crate.
- **Shared ownership** (`Rc`, `Arc`) only with its reason written next to it.
- **No work per edit proportional to the file** (FM-03): a copy of the text, a walk from its start
  or an allocation of its size.
- **Durability never relies on `Drop`** (SD-04, SD-05).

Visibility and text:

- **`pub` is the API in `lib.rs`;** everything else is `pub(crate)` or private
  ([building blocks](../architecture/building-blocks.md#the-directories)).
- **Every string the interface shows** is marked with `@tr()` from the first view (**proposal**,
  P15).

## Suppressions

- **A lint is suppressed only by `#[expect(<lint>, reason = "<why>")]`** on the narrowest item.
  An `#[expect]` will "issue a warning, if the expectation is unfulfilled"
  ([lint check attributes][expect]), and `build.warnings` turns that warning into an error, so a
  suppression whose cause is gone fails the build. A lint at `forbid` admits no suppression.
- **Never** `#[allow]`, a suppression at crate level, a level lowered in `[lints]` or `--cap-lints`
  to get a build through.

## Comments

One standard covers every comment of the repository: Rust, TOML, YAML and shell. It is the same in
every file and for every author, and a change to it is a decision of the maintainer. A comment
that breaks it fails review, like a warning. No tool enforces these rules.

| # | Rule | Reason |
| --- | --- | --- |
| C1 | American English, complete sentences that end with a period, present tense, impersonal technical voice | One voice; a reader never has to tell an opinion from a rule |
| C2 | ASCII only | Readable in every terminal, diff and log, with no look-alike characters |
| C3 | Rust: `//` for a comment, `///` for the documentation of an item, `//!` for that of a module; `/* */` only as corpus data. `#` in TOML, YAML and shell | One syntax per kind of text |
| C4 | At most 100 columns, the rustfmt `max_width` ([max_width][max-width]). rustfmt does not wrap comments by default (`wrap_comments` is `false` and unstable), so review checks it. Only a URL, a path, a regular expression or a corpus line may exceed it | The width of the code |
| C5 | A comment sits on its own line, above the code it explains. On a code line, only a corpus mark and `# vX.Y.Z` after an action pinned by commit. `// SAFETY:` goes on the lines "preceding the unsafe block with nothing appearing in between" ([undocumented_unsafe_blocks][safety]) | Each allowed form is read by a tool |
| C6 | Every file that accepts comments opens with the header below | The reader finds the owning document from any file |
| C7 | A comment states what the code cannot: the reason, the contract, the source, the limit. It never paraphrases the code | A paraphrase goes stale as soon as the code changes |
| C8 | State, not history: no "now", "new", "old", "still", "already", "changed", "used to" | History is in git |
| C9 | A technical claim carries its source in one of three forms: `(<document title>, <section>)`; `Measured on YYYY-MM-DD with <tool> <version>.`; `Not verified: <reason>.` | A claim without a source cannot be checked |
| C10 | A decision is cited as `the maintainer's decision of YYYY-MM-DD (<ID>)`; pending work by its ID in [pending decisions](../risks/pending-decisions.md). No `TODO`, `FIXME` or `XXX` | Pending work has one owner, not one per file |
| C11 | A file is cited by its path from the repository root (`docs/...`, `crates/...`) | The path works from any directory |
| C12 | Never a person's name or user name ("the maintainer"), a mention of the tools that helped write the code, or commented-out code outside a corpus | The code describes the product, not who or what wrote it |

The header (C6) of a Rust file is its module documentation, with the fields of
[file roles](../architecture/file-roles.md#what-each-file-declares):

```text
//! Responsibility: <one sentence: the one design decision the file hides.>
//!
//! Role: <orchestrator, coordinator or specialist>
//! Commanded by: <path from the repository root, or none in lib.rs>
//! Criticality: <data, security, availability or degraded; every level that applies>
//! Documented in: <path from the repository root>[, section "<heading>"]
//!
//! <Optional paragraphs: rules, sources, limits.>
```

TOML, YAML and shell use `#`, and open with one sentence, what the file is or does, followed by
`Documented in:` and the optional paragraphs. In `app`, the registration of an
[extension](../architecture/building-blocks.md#extensions) is under this comment, and the section
lists the extensions in the order they entered:

```text
// Extension: <what it adds>.
// Criticality: <the levels of its header>.
// Documented in: <path from the repository root>[, section "<heading>"]
```

Corpus marks are
`// reject: <the defect>` and `// accept: <the form>`, with no final period. Corpus code is data:
rustfmt leaves it as written (`#[rustfmt::skip]`, [rustfmt][rustfmt-skip]), but its comments follow
this standard.

[build-warnings]: https://doc.rust-lang.org/cargo/reference/config.html#buildwarnings
[ws-lints]: https://doc.rust-lang.org/cargo/reference/workspaces.html#the-lints-table
[forbid]: https://doc.rust-lang.org/rustc/lints/levels.html#forbid
[clippy-groups]: https://github.com/rust-lang/rust-clippy/blob/master/README.md
[cognitive]: https://clippy.rust-lang.org/master/index.html#cognitive_complexity
[cargo-lints]: https://doc.rust-lang.org/cargo/reference/lints.html#missing_lints_inheritance
[dbg]: https://doc.rust-lang.org/std/macro.dbg.html
[groups-priority]: https://clippy.rust-lang.org/master/index.html#lint_groups_priority
[api-types]: https://rust-lang.github.io/api-guidelines/type-safety.html
[result]: https://doc.rust-lang.org/std/result/index.html
[expect]: https://doc.rust-lang.org/reference/attributes/diagnostics.html#lint-check-attributes
[max-width]: https://github.com/rust-lang/rustfmt/blob/main/Configurations.md#max_width
[safety]: https://clippy.rust-lang.org/master/index.html#undocumented_unsafe_blocks
[rustfmt-skip]: https://github.com/rust-lang/rustfmt/blob/main/README.md
