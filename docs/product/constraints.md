# Constraints

Owner: what the project may not choose freely: the language, the platform, the licenses, the
machine of reference, the way of working, and the conditions before any code. The reasons of the
technical choices are in the [decisions](../decisions/).

## Technical constraints

| Constraint | Holds | Owner of the detail |
| --- | --- | --- |
| Language | Rust for the core and for the frontend; the frontend uses Slint and comes after the core | [ADR-0001](../decisions/ADR-0001-rust-and-slint.md) |
| Toolchain | The project's own code builds with the toolchain pinned in the repository | [toolchain and build](../engineering/toolchain-and-build.md) |
| Platform | Linux x86_64 only; another platform enters by a decision of its own, with a CI job of its own | NFR-PORT-01 |
| Network | The core listens on no socket and starts no connection without a gesture of the person | NFR-SEC-03, NFR-PRIV-01 |
| License of the project | The project's own software is `AGPL-3.0-only`; its original documentation is `CC-BY-SA-4.0` | [NOTICE](../../NOTICE) |
| License of a dependency | It allows the distribution of the whole under `AGPL-3.0-only`, and it is checked before adoption | [supply chain](../engineering/static-analysis-and-supply-chain.md) |
| New dependency | Enters only with the maintainer's approval | [supply chain](../engineering/static-analysis-and-supply-chain.md) |

Slint is offered under `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR
LicenseRef-Slint-Software-3.0` (the `license` field of the crate `slint` 1.19.1 in the crates.io
API, read on 2026-12-05). The AGPL-3.0 permits combining a covered work with a work under version 3
of the GNU GPL into a single combined work ([LICENSE](../../LICENSE), section 13, lines 553 to 559).
Which of the three offers the project takes is part of the dependency's adoption. This is a reading
of the license texts, not legal advice.

## The machine of reference

The machine the project is developed and measured on is the source of truth of every version and
every measurement.

| Item | Value | Source |
| --- | --- | --- |
| Operating system | CachyOS, x86_64, kernel 7.3.8-1-cachyos | `/etc/os-release`, `uname -r`, measured on 2026-12-09 |
| Processor and memory | 8 cores and 16 threads; 21 GiB | `lscpu`, `/proc/meminfo`, measured on 2026-12-09 |
| Disk | NVMe | `lsblk`, measured on 2026-12-09 |
| Rust toolchain | Rust 1.100.1 through rustup 1.29.3, with Clippy 0.1.100 and rustfmt 1.11.0; the latest stable on that day. The same versions in the toolchain image of the CI ([ADR-0003](../decisions/ADR-0003-one-toolchain-image.md)) | `rustc -Vv`, `cargo clippy -V`, `rustfmt -V`, `rustup check`, measured on 2026-12-09, on the host and in the image |

A measurement from another machine (a CI runner, a contributor's computer) is no proof on this one:
it keeps its date and its machine, or it is measured again here. An old version, an environment step
or an exception enters only with a primary source or a measurement.

The measurements that other files took on 2026-12-05 or earlier ran on the same hardware under
Pop!_OS 26.04 LTS; each keeps that date, and one that depends on the system is NOT VERIFIED under
CachyOS until it is taken again.

## Organizational constraints

- **One maintainer.** The maintainer decides every change of scope, architecture or rule, and
  approves the design of a change before its code is written.
- **One branch, `main`, changed only by pull request.** Every change arrives as a pull request,
  the maintainer's included, and merges only with the required checks of the CI green
  ([gates](../engineering/gates.md#the-ci)).
- **Every commit carries the sign-off of the Developer Certificate of Origin**
  ([DCO.txt](../../DCO.txt)); GitHub requires it also of a commit made in its web interface
  (`web_commit_signoff_required`).
- **The contract between the UI and the core changes only by an approved ADR**
  ([contract](../architecture/contract.md)).
- **Nothing outside the scope enters**: databases, Grafana, remote work over SSH, notebooks. The
  only container is the toolchain image of the CI and of the development box
  ([ADR-0003](../decisions/ADR-0003-one-toolchain-image.md)).

## Engineering before code

Code without planning is technical debt. Code of the IDE enters only after the maintainer closes
five conditions; the maintainer closed all five on 2026-12-10, so code enters by the milestones of
the [definition of done](../engineering/definition-of-done.md#the-order-of-the-milestones).

```mermaid
flowchart TD
    C1["1. Reliable gates and tests"] --> CODE
    C2["2. Stable engineering standard<br/>and architecture"] --> CODE
    C3["3. Each known failure mode<br/>prevented by a rule"] --> CODE
    C4["4. Bounded scope<br/>and product vision"] --> CODE
    C5["5. Functional and quality requirements,<br/>with measured limits and acceptance tests"] --> CODE
    CODE["Rust code of the IDE"]
```

| Condition | Owners |
| --- | --- |
| 1. Gates and tests | [gates](../engineering/gates.md), [test strategy](../engineering/test-strategy.md) |
| 2. Engineering standard and architecture | [code standard](../engineering/code-standard.md), [building blocks](../architecture/building-blocks.md) |
| 3. Known failure modes | [failure modes](../risks/failure-modes.md) |
| 4. Scope and product vision | [vision and scope](vision-and-scope.md) |
| 5. Requirements and limits | [functional](../requirements/functional.md) and [quality](../requirements/quality.md) requirements |

There is no deadline. A milestone is done only by the
[definition of done](../engineering/definition-of-done.md).

## Conventions

- **English** for everything a contributor sees: identifiers, comments, messages, file and
  directory names, workflows, documents, commits and pull requests.
- **The documents** follow the [rules of this tree](../README.md#rules-of-this-tree).
- **The comments** follow the standard of the [code standard](../engineering/code-standard.md).
