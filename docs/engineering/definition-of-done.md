# Definition of done

Owner: when a change and when a milestone may be called done, and the scopes a pull request is
built in. "Done" without every item is not done: it is "partial", with the list of what is
missing. The five conditions before any code are
in [constraints](../product/constraints.md#engineering-before-code).

## A pull request and its scopes

A pull request delivers one capability, and it is built in scopes, one commit each (the
maintainer's decision of 2026-12-11):

1. **The plan comes first.** The pull request opens as a draft, and its description names the
   capability and lists the scopes: the files of each one and the criterion it closes. The
   maintainer approves that list before the code
   ([constraints](../product/constraints.md#organizational-constraints)); a change of the list
   changes the description first.
2. **A scope changes at most three `.rs` files of `src/`,** with their tests and the document of
   their crate in the same commit. The scopes go from the bottom up: a file is written after the
   files it uses ([file roles](../architecture/file-roles.md#the-three-roles)). A pull request of
   documents or configuration alone is one scope.
3. **A scope is a change:** it meets every item of [every change](#every-change) alone, so it
   builds and its tests pass without the scopes after it.
4. **A scope starts after the one before it is green in the CI.** A newer push cancels the run of
   the CI on the same pull request (`cancel-in-progress: true` in `.github/workflows/ci.yml`), so
   a scope pushed early leaves the one before it unchecked.
5. **The squash keeps every scope.** The merge writes the message of every commit of the pull
   request into the commit that reaches `main` (`squash_merge_commit_message` is
   `COMMIT_MESSAGES`, read through the GitHub API on 2026-12-11), so the `Measured:` and
   `Not verified:` of each scope stay in the history.

## Every change

1. **Zero warnings** of rustc and Clippy, in every target of the workspace, with the tests
   (NFR-QUA-01, NFR-QUA-02; [code standard](code-standard.md#lint-levels)).
2. **The layout of rustfmt** (`cargo fmt --all --check`).
3. **Tests green** in the debug and release profiles, with `--locked` (NFR-QUA-03).
4. **A test for the behavior added,** a mutant for each guard added, and a test that fails without
   the fix of a defect ([test strategy](test-strategy.md#rules-of-every-test)).
5. **No `unsafe`** outside a crate an ADR names (NFR-QUA-05), and no new dependency without the
   checks of the [dependency policy](supply-chain.md#the-dependency-policy).
6. **Performance measured before and after** at the four sizes, when the change touches a path that
   depends on the size of a file or of the workspace
   ([performance](test-strategy.md#performance)).
7. **The owning document updated in the same commit,** when the change alters one of its facts. A
   responsibility created, changed or removed enters the diagrams of its crate in the same commit
   ([file roles](../architecture/file-roles.md#the-life-of-a-responsibility)).
8. **The explicit list of what was not verified:** an environment, a platform or a case the change
   did not exercise.
9. **A commit with the sign-off of the DCO** (`git commit -s`, [DCO.txt](../../DCO.txt)), whose
   message states what was measured and what was not verified.

The checks of the nightly job and of the gates of the project run in the CI
([gates](gates.md)); a change that one of them fails is not done.

## Every milestone

- **The done criteria are written before the code,** each with a number, a method and the test that
  enforces it.
- **The milestone closes** with the measurement of each criterion, or with an explicit NOT PROVEN.
- **A defect of data loss or of security** found on the way comes before the rest of the milestone.

## The order of the milestones

The maintainer's decision of 2026-12-10. Each step waits for the decisions it names
([pending decisions](../risks/pending-decisions.md)); a crate is born with its first code, never
empty ([building blocks](../architecture/building-blocks.md#the-crates)).

```mermaid
flowchart LR
    M1["1. the workspace and base<br/>after the lint levels,<br/>P08 (1), the rank key"]
    M1 --> M2["2. sys-fs, codec<br/>after P10, P17"]
    M2 --> M3["3. rt, protocol, app<br/>after P04, P07"]
    M3 --> M4["4. storage, sys-io,<br/>sys-process, launch"]
    M4 --> M5["5. workspace,<br/>then the rest of N0"]
```

1. The Cargo workspace and `base`, which uses only `std`, so it waits for no dependency. The
   three approvals it waited for, all in the manifests it creates, are the maintainer's decision
   of 2026-12-11: the [lint levels](code-standard.md#lint-levels); item 1 of P08, `unsafe_code`
   forbidden, which M1-2 checks; and the key of the rank
   ([building blocks](../architecture/building-blocks.md#the-mechanism)). The profiles keep the
   defaults of Cargo until P08 is decided.
2. `sys-fs` and `codec`. The two decisions it waited for are the maintainer's decision of
   2026-12-12: `serde_json` for `codec` (P10) and `rustix` for the system calls `std` lacks (P17)
   ([building blocks](../architecture/building-blocks.md#the-crates-from-outside)). `codec` is the
   first parser of external input, so fuzzing joins the nightly job with it, with its first fuzz
   target. `sys-fs` opens with `O_NOFOLLOW`
   ([persistence](../architecture/persistence.md#writing-rules)). The check of the crate graph
   and the gate of file roles enter with the second crate of the core, the first of `crates/`
   after `base`, since a crate of `tools/` is not part of the core; the gate runs over `base` too
   ([gates](gates.md#the-ci)). P20 is decided on the first file of `sys-fs`, and P22 with the
   corpus of the gate ([pending decisions](../risks/pending-decisions.md)).
3. `rt` and `protocol`, designed after P04 and P07, with `app` answering only the ping and the
   initialization. The test client of the contract drives the core from the wire to the domain.
4. `storage`, `sys-io`, `sys-process` and `launch`, with the hostile project test
   ([processes and trust](../architecture/processes-and-trust.md#the-hostile-project)).
5. `workspace`, and then the rest of N0, one capability at a time.

## The criteria of each milestone

The criteria of a step are written here before its code. Code of the IDE enters only after the
five conditions of [constraints](../product/constraints.md#engineering-before-code).

### Milestone 1: the workspace and base

| # | Criterion | Method | Test that enforces it |
| --- | --- | --- | --- |
| M1-1 | `rust-toolchain.toml` pins `channel = "1.100.1"`, the version of the toolchain image ([ADR-0003](../decisions/ADR-0003-one-toolchain-image.md)), with `profile = "minimal"` and `components = ["clippy", "rustfmt"]` ([toolchain and build](toolchain-and-build.md#the-toolchain)) | `rustc --version` in the image prints the pinned version | Mutant: another channel fails the CI, since the image installs no toolchain (`RUSTUP_AUTO_INSTALL=0`) |
| M1-2 | The lint levels live in `[workspace.lints]`, `base` inherits them, `unsafe_code` is forbidden, and `.cargo/config.toml` sets `build.warnings = "deny"` ([code standard](code-standard.md#lint-levels)) | `cargo clippy --workspace --all-targets --locked` gives zero findings | Mutants: an `unsafe` block, and a member without `[lints] workspace = true`, each fail it with exit status 101 (both measured on 2026-12-10 with Cargo 1.100.1) |
| M1-3 | The jobs "Format and lint", "Tests", "Dependency graph" and "Nightly" of the [CI](gates.md#the-ci) run on every push to `main` and every pull request, the tests in debug and with `--release`, the doctests also on the nightly toolchain (the maintainer's decision of 2026-12-11) | The run of the CI on the commit of the milestone | A failing test in a pull request fails "Tests"; a member without `publish = false` fails "Dependency graph" with status 4 (measured on 2026-12-10 with cargo-deny 0.22.3); a `compile_fail` doctest stopped by an error other than the code it names fails "Nightly" ([test strategy](test-strategy.md#the-checks-that-need-a-nightly-toolchain)) |
| M1-4 | `base` has no dependency but `std` | `cargo metadata --format-version 1` lists no dependency of `kinein-base` | The same output, read by the check of the crate graph when it enters (step 2) |
| M1-5 | The units are distinct types: `LineIndex`, `ByteOffset`, `ByteColumn`, `Utf16Column`, `ScalarColumn`; a column of one unit never passes as another, nor as a bare integer ([text and positions](../architecture/text-and-positions.md#inside-the-core)) | Doctests marked `compile_fail` | Each doctest compiles once its mistake is removed, so it fails for the mistake alone |
| M1-6 | The conversion of a column between bytes, UTF-16 and scalars runs on one line, takes that line and never the whole text, and gives the columns of the four prefixes of the [measured table](../architecture/text-and-positions.md#the-unit-of-each-component) in both directions | Unit tests on the four prefixes | Mutant: counting bytes as UTF-16 fails the test of `/*😀*/` |
| M1-7 | A column inside a character or past the end of the line is a named error, never a panic and never a rounded column | Unit tests at each boundary of the four prefixes | Mutant: a rounding to the next character fails |
| M1-8 | `DeadlineExceeded` and `RequestCancelled` are distinct causes, and neither is "stale" (E7, FM-19) | Unit test on the error type | Mutant: mapping one onto the other fails |
| M1-9 | A `Deadline` over the `Clock` port expires exactly at its instant, with the `FakeClock`, and no test sleeps (E10) | Unit tests one tick before and at the instant | Mutant: `>` for `>=` fails the test at the instant |
| M1-10 | `RequestId`, `Generation` and `JobId` are distinct types, and a `Generation` only grows | Doctests marked `compile_fail`; a unit test on the successor | Mutant: a successor that does not grow fails |

Not in milestone 1, each with the step that brings it: the property test of the round trip of
units (step 2); the check of the crate graph (step 2); `CanonicalPath`, written in `base`
when `sys-fs` first needs it (step 2); the measurement at the four sizes, since no path of `base`
depends on the size of a file.

### Milestone 2: sys-fs and codec

| # | Criterion | Method | Test that enforces it |
| --- | --- | --- | --- |
| M2-1 | `sys-fs` refuses an own file that is a link or is not a regular file, with a named cause: it never follows the link, and never blocks on the open ([writing rules](../architecture/persistence.md#writing-rules); [the file system](../architecture/failures.md#the-file-system)) | Integration tests in a temporary directory: a link to a regular file, a directory and a FIFO, whose open for reading blocks until a writer opens it unless `O_NONBLOCK` is set ([POSIX open][posix-open]) | Mutants: an open without `O_NOFOLLOW` fails the test of the link, which then opens ([writing rules](../architecture/persistence.md#writing-rules)); dropping the check of the type fails the test of the directory |
| M2-2 | The atomic write of `sys-fs`: a temporary file in the directory of the destination, `fsync`, rename, `fsync` of the directory (NFR-DUR-02). A failure at any step, with each cause of [the file system](../architecture/failures.md#the-file-system), leaves the destination whole and no temporary file | Tests over a fake file system that fails at each step with each cause; what the level `data` adds to them is P20 | Mutants: a write in place fails the test of a failure during the write; leaving the temporary file fails the check of the directory. The two `fsync` calls change nothing a test sees without a crash of the system: NOT PROVEN by a test, and review checks their order |
| M2-3 | `codec` decodes 127 nested levels of JSON and refuses 128 with a named cause, never a panic and never an overflow of the stack ([building blocks](../architecture/building-blocks.md#the-crates-from-outside)) | Unit tests at the depths 127, 128 and 100,000 | The test at 128 fails if the feature `unbounded_depth` of `serde_json` reaches the build through the unification of features |
| M2-4 | Malformed input to `codec` is a named cause: never a panic, and never a value in part ([rules of every failure](../architecture/failures.md#rules-of-every-failure)) | A fuzz target of the decoder, run in the nightly job under AddressSanitizer for a round whose length is measured with the target ([test strategy](test-strategy.md#the-checks-that-need-a-nightly-toolchain)) | Mutant: a panic planted on an input of the corpus of the target fails the round |
| M2-5 | A column survives a round trip of units: on any line with multi-byte characters, a byte column at a character boundary, converted to UTF-16 and to scalars and back, gives the same column ([test strategy](test-strategy.md#layers)) | A property test with `proptest`, a dev-dependency of `base` adopted by the [policy](supply-chain.md#the-dependency-policy) | Mutant: counting bytes as UTF-16 fails it, as in M1-6 |
| M2-6 | The check of the crate graph rejects an edge to an equal or higher rank, `sys-process` used by a crate other than `launch`, and Slint in the core ([building blocks](../architecture/building-blocks.md#what-enforces-each-rule)); `base` has no dependency but `std` (M1-4) | The [method](gates.md#the-method): N of N planted defects rejected, M of M correct forms accepted, recorded in [the record](gates.md#the-record) | The mutants of the check, each failing its corpus |
| M2-7 | The gate of file roles enforces each rule of [file roles](../architecture/file-roles.md#what-enforces-each-rule) on `base` and on the crates of step 2, with the hard forms of its corpus | The same method; P22 is decided with the corpus | The mutants of the gate, each failing its corpus |

Not in milestone 2, each with the step that brings it: the modes 0700 and 0600 of own files and
the catalog of own files, with `storage` (step 4); the write with the expected content and the save
of a workspace file that is a link (step 5); Miri, which joins the nightly job
with the first `unsafe` block of the project ([gates](gates.md#the-ci)); the feature `derive` of
`serde`, decided with its own adoption. If `sys-fs` takes a `CanonicalPath`, its criterion is
written here before its code.

[posix-open]: https://pubs.opengroup.org/onlinepubs/9799919799/functions/open.html
