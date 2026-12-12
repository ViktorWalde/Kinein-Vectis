# Test strategy

Owner: the rules every test follows, the test layers, the checks that need a nightly toolchain,
the acceptance against the reference IDEs, the complexity test and the method of the performance
measurements. The limits are in the
[quality requirements](../requirements/quality.md); the gates that run the tests, in
[gates](gates.md).

State on 2026-12-11: the first tests are those of `base` ([base](../crates/base.md)). Each layer
below is born with the first code it proves.

## Rules of every test

- **The proof uses the real tool.** A test that needs Cargo or rust-analyzer and does not find it
  is NOT PROVEN, never passed. A fake tool serves the failure paths: hung, crashed, malformed.
- **No test synchronizes on a fixed time** (E10, [FM-16](../risks/failure-modes.md)). It waits for
  an event; a fake tool holds a lock the test controls; time moves only through the `FakeClock`
  ([ports](../architecture/building-blocks.md#ports-and-adapters)).
- **A deadline is a parameter of the test,** never a constant hidden in the code under test.
- **Tests share no state of the process.** By default the tests "run in parallel using threads",
  so they must not depend "on any shared state, including a shared environment" ([The Book][book]).
  `set_var` "is sound to call in a single-threaded program" ([set_var][set-var]), and the 2024
  edition marks it `unsafe` ([newly unsafe functions][unsafe-2024]), so `forbid(unsafe_code)`
  rejects it at compile time. No test changes the current directory of its own process, and no
  test reads or writes the directories of the person who runs it.
- **A test states the observable contract,** not the implementation; a refactoring does not edit
  the tests that prove it.
- **Every guard has a mutant** that disables it and must fail the test.
- **A test checks the artifact of its own run** ([FM-17](../risks/failure-modes.md)). A test that
  runs a binary takes its path from `CARGO_BIN_EXE_<name>`, "The absolute path to a binary target's
  executable", and "Binaries are automatically built when the test is built"
  ([environment variables][bin-exe]).
- **The suite passes in the debug and release profiles** (NFR-QUA-03).
- **A fixed defect gets a test** that fails without the fix.
- **Flakiness is measured in batches.** A test of concurrency, of a process or of a deadline runs
  in a batch, under the load of the whole suite, before it enters; one failure in the batch is a
  defect. The batch is 2,000 runs of the test binary of the crate, 16 at a time, in the debug and
  the release profiles (the maintainer's decision of 2026-12-11).

## Layers

| Layer | What it proves | Where | Tool |
| --- | --- | --- | --- |
| Unit | The rules and algorithms of a crate, with the test doubles of its ports: no loop, no process | The `#[cfg(test)]` module of the crate | The test harness of `cargo test` |
| Integration | The public API of a crate | `crates/<crate>/tests/` | Same |
| Property | An invariant over random input: the two copies of a document stay equal (FR-ED-01); a position survives a round trip of units | Unit or integration | `proptest`, a dev-dependency adopted with the first property test (the maintainer's decision of 2026-12-10) |
| Ordering and concurrency | Forced interleavings: an old generation discarded (E6), a cancellation, one resource in series | Unit, with the manual loop | `loom` only if P07 shares state |
| Contract | Both sides against the single source; a change on one side only fails (NFR-CON-01) | The contract crate and the test client | [Contract](../architecture/contract.md) |
| Acceptance | Each requirement against its reference IDE | The layer that fits the case | [Below](#acceptance-against-the-reference-ide) |
| Complexity | No path grows faster than its input (NFR-PERF-01) | One test per path | [Below](#complexity) |
| Performance | The limits of NFR-EXE-01, NFR-EDIT-01, NFR-EDIT-02 and NFR-MEM-01 | The release build, on the machine of reference | [Below](#performance) |
| Panic | A panic in any thread ends the core (E5) | The core binary as a child: "The rustc test harness currently requires unwind behavior" ([profiles][profiles]) | P08 |
| Crash | `kill -9` on each process, with the loss measured (NFR-DUR-01) and no orphan left | The binaries as children | |
| Hostile project | Zero marks of a hostile workspace without trust (NFR-SEC-01) | Integration, through the launcher | [Hostile project](../architecture/processes-and-trust.md#the-hostile-project) |
| Fuzz, Miri, sanitizer | Undefined behavior and crashes on external input | The nightly job | [Below](#the-checks-that-need-a-nightly-toolchain) |
| Mutation | Code that no test fails on | The whole workspace | `cargo mutants --workspace`, in the toolchain image (the maintainer's decision of 2026-12-10), with `CARGO_BUILD_WARNINGS=warn` in front. A mutant often leaves a variable unused, and `build.warnings = "deny"` would make it unviable: measured on 2026-12-11 with cargo-mutants 27.1.0 on `base`, the mutant of `Display::fmt` is unviable without the variable and caught with it |
| Build | The hardening of the binary that was built | The release binary | [Toolchain and build](toolchain-and-build.md#the-hardening) |

## The checks that need a nightly toolchain

They run in a CI job of their own on `$VECTIS_NIGHTLY`, the nightly toolchain of the image
([toolchain and build](toolchain-and-build.md#the-toolchain)), and never build the product (the
maintainer's decision of 2026-12-10, P09; NFR-QUA-04): the check of the doctests compiles the
library only to run them, and nothing built on the nightly toolchain ships. The trigger of the job
and of each check is in [gates](gates.md#the-ci).

| Check | What it finds | Where it runs |
| --- | --- | --- |
| Error codes of the doctests | A `compile_fail` doctest stopped by an error other than the code it names, such as a `compile_fail,E0308` block over a misspelled name (E0425), which then proves nothing about its types. The rustdoc book offers the code only "on nightly", and its check is "unlikely to be stabilized" ([rustdoc][rustdoc-codes]). Measured on 2026-12-11 on a scratch crate: Rust 1.100.1 passes such a doctest, and `nightly-2026-12-09` fails it with "Some expected error codes were not found"; on 1.100.1 the block still runs as `compile_fail`, not as the plain text the book describes | The `compile_fail` doctests of every crate (M1-5, M1-10), with `cargo test --doc --workspace --locked` |
| Miri | "an Undefined Behavior detection tool for Rust", which can "detect unsafe code that fails to uphold its safety requirements" ([Miri][miri]) | The tests of each crate with `unsafe` (P08), with the sysroot built in the image (`MIRI_SYSROOT`), so a run needs no network. It cannot follow C code: the program "has no access to most platform-specific APIs or FFI" |
| AddressSanitizer | Memory errors at run time, `-Zsanitizer=address`, supported on `x86_64-unknown-linux-gnu` ([sanitizer][sanitizer]) | The fuzz targets, including the one over tree-sitter, whose C runtime Miri cannot run |
| Fuzzing | Crashes and broken invariants on input the fuzzer mutates, with `cargo-fuzz`. It runs with `--target x86_64-unknown-linux-gnu`: its musl binary defaults to its own target, where the sanitizer fails with "sanitizer is incompatible with statically linked libc" (measured on 2026-12-10) | One target per parser of external input ([threat model](../architecture/threat-model.md#the-workspace-and-the-core)): the messages of the contract, the content of a file, the output of each tool, the use of tree-sitter. The corpus is versioned; the CI runs a short round |

## Acceptance against the reference IDE

```mermaid
flowchart LR
    REF["reference IDE<br/>version and source"] --> CASE["fixture and the<br/>observable result"]
    CASE --> TEST["acceptance test"]
    MUT["mutant that breaks<br/>the behavior"] -->|must fail| TEST
```

- **The behavior** comes from the reference IDE the requirement names
  ([the reference IDEs](../product/vision-and-scope.md#the-reference-ides)): its source code or its
  official documentation, with the version. A behavior observed by running the IDE records the
  version and the steps.
- **The test** states that behavior as a fixture and an observable result: a message of the
  contract, a file on disk, a process started or refused. It never calls into the implementation,
  and a mutant that breaks the behavior must fail it.
- **A known defect of the reference** is never copied: the requirement states the divergence and its
  reason ([ADR-0002](../decisions/ADR-0002-the-core-owns-the-truth.md)), and the test proves the
  divergent behavior.
- **No reference** for a behavior: the test proves the expected behavior and the handling of each
  of its failures.

## Complexity

- **The fixtures** are the four Rust files of the
  [measurement reference](../requirements/quality.md#measurement-reference), 85, 2,500, 20,000 and
  40,000 lines, generated from a fixed seed and versioned with their generator.
- **Each path** that depends on the size of a file or of the workspace runs at the four sizes, and
  fails when the time from 20,000 to 40,000 lines grows past the limit of NFR-PERF-01 (P02).
- **The time is CPU time** of the work measured, not wall time: the load of the machine weighs less
  on it, though the frequency of the processor and the caches still move it. Each size runs several
  rounds, and the verdict uses their median (**proposal**; the number of rounds is fixed with the
  first test).

## Performance

- **Before and after,** always with the same fixture, the same method, the release profile and the
  machine of reference; each measurement states its date, binary, profile and method.
- **The editor** (NFR-EDIT-02): first the component alone, then the integrated product, by the same
  method ([editing](../architecture/editing.md#acceptance)). At 1280x800: key to frame (p95 and
  worst case), opening to the first frame, CPU while typing, and RSS. The rounds of the reference
  and of the candidate alternate, so a drift of the machine reaches both.
- **Memory** is the RSS of the core read from `/proc/<pid>/status` (NFR-MEM-01).

## NOT VERIFIED

- How Slint lets a test inject a key and time the frame it produces: needed for key to frame.
- Whether `clock_gettime` with `ClockId::ProcessCPUTime` of `rustix` reads the CPU time of the
  work measured: `std` has no such call, and the `rustix` one, read in its source (`src/clockid.rs`
  and `src/time/clock.rs` of rustix 1.1.6), has not run.
- Which rate of flakiness a batch of 2,000 runs detects: no test with a known rate of failure has
  run in one.
- Whether AddressSanitizer instruments the C runtime of tree-sitter when its build script compiles
  it: that depends on the flags the build script passes.
- How long a fuzzing round in the CI must run to find anything: measured with the first target.

[book]: https://doc.rust-lang.org/book/ch11-02-running-tests.html
[set-var]: https://doc.rust-lang.org/std/env/fn.set_var.html
[unsafe-2024]: https://doc.rust-lang.org/edition-guide/rust-2024/newly-unsafe-functions.html
[bin-exe]: https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates
[profiles]: https://doc.rust-lang.org/cargo/reference/profiles.html#panic
[miri]: https://github.com/rust-lang/miri/blob/master/README.md
[rustdoc-codes]: https://doc.rust-lang.org/rustdoc/unstable-features.html#error-numbers-for-compile-fail-doctests
[sanitizer]: https://doc.rust-lang.org/beta/unstable-book/compiler-flags/sanitizer.html
