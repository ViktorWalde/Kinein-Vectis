# ADR-0001: Rust for the whole IDE, the core first, and a Slint frontend

Owner: why the IDE is written in Rust, why the core comes before the frontend, why the frontend
uses Slint with the look of [frontend](../frontend/), and why Rust is the first language the IDE
supports. The processes and what each one decides are in [context](../architecture/context.md).

- **Status:** accepted.
- **Decided by the maintainer:** 2026-12-04 (Rust for the core and the frontend, the core first);
  2026-12-05 (the look of the frontend, the order of the languages, only the Rust toolchain to
  build the IDE).

## Context

- **One maintainer** writes the algorithms, the concurrency, the protocol and the logic of the
  core ([constraints](../product/constraints.md#organizational-constraints)). A defect that no
  review catches and no test was written for reaches the person, unless a tool rejects its whole
  class.
- **Security and durability come first** among the quality goals
  ([vision and scope](../product/vision-and-scope.md#quality-goals)). The core reads untrusted
  files, holds the typed text in memory, runs several threads and waits on processes it does not
  control ([execution](../architecture/execution.md)).
- **The IDE is developed in itself** ([levels](../requirements/functional.md#levels)): the first
  language it supports is the one it is written in.
- **The look of the frontend is designed** down to each measure ([frontend](../frontend/)); no
  frontend code exists.

## Decision

1. **The core and the frontend are written in Rust.**
2. **The core comes first.** It passes its own tests against the reference IDEs, driven by a test
   client over the contract; the frontend comes after it
   ([context](../architecture/context.md#the-frontend-comes-after-the-core)).
3. **The frontend uses Slint and keeps the look of [frontend](../frontend/):** the colors, type,
   measures, shapes, icons and the anatomy of each component and of the shell. Its behavior comes
   from the requirements and the reference IDEs, and it holds no logic of the core
   ([ADR-0002](ADR-0002-the-core-owns-the-truth.md)).
4. **The IDE supports Rust first, then C, then C++**; the differentiator comes after the three
   ([levels](../requirements/functional.md#levels)).
5. **Only the Rust toolchain and its methods build the IDE:** rustup, Cargo, rustc, Clippy,
   rustfmt and rustdoc. CMake, clangd, GCC and Clang are product: they belong to the requirements
   of the C and C++ levels, never to the build of the IDE.

## Reasons

| Decision | Reason | Source |
| --- | --- | --- |
| 1 | The compiler rejects whole classes of defects that one maintainer would otherwise have to catch by review: "If all you do is write Safe Rust, you will never have to worry about type-safety or memory-safety", and "Safe Rust guarantees an absence of data races" | [Meet Safe and Unsafe][nomicon-safe]; [Races][races] |
| 1 | An error is a value the compiler does not let pass in silence: "Result is annotated with the #[must_use] attribute, which will cause the compiler to issue a warning when a Result value is ignored", and every build of the project rejects a warning (NFR-QUA-01) | [std::result][result] |
| 1 | One language on both sides of the contract: its single source can be code both binaries compile (NFR-CON-01) | [contract](../architecture/contract.md#the-contract) |
| 2 | The core owns every fact, so a view can only show what a working core asserts; a test client checks the path from the wire to the domain before any view exists | [ADR-0002](ADR-0002-the-core-owns-the-truth.md) |
| 3 | A toolkit used from Rust, under a license the project can take: Slint's `GPL-3.0-only` offer combines with `AGPL-3.0-only` | [constraints](../product/constraints.md#technical-constraints) |
| 3 | The look is designed and written down to each measure; a new toolkit changes the code, not what the person sees | [visual language](../frontend/visual-language.md) |
| 4 | The IDE meets its own defects first: from N0 on, the IDE is edited, built and tested in itself | [levels](../requirements/functional.md#levels) |

The quotations were read on 2026-12-05.

## Consequences

- **The editor is the main risk of Slint.** As read on 2026-12-05, the Slint `TextEdit` hands an
  edit over with the whole text, and the documentation states no color per range
  ([editing](../architecture/editing.md#the-component)). The component is P06, chosen by
  measurement.
- **Rust leaves four choices to the project:** the execution model (P07); the safety profile,
  with `unsafe`, the panic strategy and the overflow checks (P08); the nightly toolchain for the
  checks that need it, decided on 2026-12-10
  ([toolchain and build](../engineering/toolchain-and-build.md#the-toolchain)); the system calls
  stable `std` lacks, decided on 2026-12-12
  ([building blocks](../architecture/building-blocks.md#the-crates-from-outside)). Each pending
  one has its recommendation in the [pending decisions](../risks/pending-decisions.md).
- **What the compiler does not reject**, such as a general race condition ("Rust does not prevent
  general race conditions", [Races][races]), needs a gate or a test
  ([silent defects](../engineering/silent-defects.md)).
- **Building the IDE runs the code of its dependencies:** a build script or a procedural macro of
  a dependency runs on the machine that builds
  ([threat model](../architecture/threat-model.md#the-build-and-the-shipped-binary)).
- **Until the frontend exists,** a test client over the contract drives the core, and the core is
  accepted without a view.

## NOT VERIFIED

- No candidate editor component has been measured (P06), so whether Slint reaches NFR-EDIT-02 is
  not known.
- How Slint draws a window with no system title bar on the machine of reference
  ([shell](../frontend/shell.md#not-verified)).

[nomicon-safe]: https://doc.rust-lang.org/nomicon/meet-safe-and-unsafe.html
[races]: https://doc.rust-lang.org/nomicon/races.html
[result]: https://doc.rust-lang.org/std/result/index.html
