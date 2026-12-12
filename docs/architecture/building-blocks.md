# Building blocks

Owner: which crates the core has, what each one does, who may use whom, where an extension lives,
and what enforces it.
The files inside a crate are in [file roles](file-roles.md); the processes and who decides what
are in [context](context.md).

State: the decomposition into these modules was approved by the maintainer on 2026-11-25; its
form as crates of a Cargo workspace is the maintainer's decision of 2026-12-11. `base` is the one
crate that exists ([base](../crates/base.md)). The
inside of `rt` and of `protocol` waits for P07 and P04; this page fixes only their boundary.

## The problem, before the solution

The failure modes this page prevents share one cause: nothing stopped a module from using another,
so the dependency was whatever compiled. Processes created in many places
([FM-06](../risks/failure-modes.md)), infrastructure in the domain (FM-21), one object with the
state of every module (FM-22) and routing by a chain of conditions (FM-23). Convention holds none
of these; the core puts the direction of the dependencies where a mistake fails a check.

## The mechanism

1. **A module is a crate**, a member of the Cargo workspace of the repository. A crate reaches only
   the crates its manifest declares, and only their public items: `pub(crate)` "makes an item
   visible within the current crate" ([Visibility and privacy][visibility]). "Who uses whom" is
   exactly the dependency graph of the manifests.
2. **The Cargo graph alone is not enough.** "Usually the resolver does not allow cycles in the
   graph, but it does allow them for dev-dependencies" ([Resolver][resolver]). So each crate
   declares a **rank**, an integer, in its manifest as `rank` under `[package.metadata.kinein]`
   (the maintainer's decision of 2026-12-11). `[package.metadata]` "is
   completely ignored by Cargo and will not be warned about" ([manifest][manifest]): with
   `rank = 0` there, `cargo check` gives no warning and `cargo metadata` reports
   `{"kinein": {"rank": 0}}` (measured on 2026-12-11 with Cargo 1.100.1). A check over
   the output of `cargo metadata`, with every kind of dependency (normal, build and dev), rejects an
   edge to an equal or higher rank: with every edge going down, a cycle is impossible, and so is
   going up a layer.
3. **A restricted crate.** `sys-process`, which creates processes, may be a dependency only of
   `launch`.
4. **Inside a crate**, Clippy rejects a call to a system function outside its place; the first
   list is process creation ([static analysis](../engineering/static-analysis.md)).

Items 2 and 3 are one check, not yet written, with mutants that must fail it: a cycle through a
dev-dependency, an edge going up, an edge within one rank, and `sys-process` used by another crate.

## The layers

The rank is one number per crate. The blocks of ten are only for reading: the rule is "depends
only on a lower rank".

```mermaid
flowchart TB
    bin["kinein-core binary<br/>main, the product adapters of the I/O ports"]
    subgraph C6["60: composition"]
        app["app<br/>builds the graph and registers the methods"]
    end
    subgraph C5["50: the wire"]
        protocol["protocol<br/>the contract (P04), method table,<br/>wire to domain"]
    end
    subgraph C4["40: domain, Rust scope"]
        direction LR
        workspace["workspace"] --- toolchain["toolchain"] --- cargo["cargo"] --- build["build"]
        terminal["terminal"] --- editor["editor<br/>document, versions, draft"] --- lsp["lsp<br/>LSP client"] --- settings["settings"]
    end
    subgraph C3["30: launcher"]
        launch["launch<br/>launcher and trust"]
    end
    subgraph C2["20: base services"]
        direction LR
        rt["rt<br/>loop, work, deadline,<br/>cancellation, generation"] --- storage["storage<br/>XDG classes, schema,<br/>atomic write"]
    end
    subgraph C1["10: system and format"]
        direction LR
        sysfs["sys-fs"] --- sysio["sys-io"] --- sysproc["sys-process"] --- codec["codec<br/>JSON"]
    end
    subgraph C0["00: vocabulary"]
        base["base<br/>errors, Deadline, Clock,<br/>ids, paths, position units"]
    end
    bin --> C6 --> C5 --> C4 --> C3 --> C2 --> C1 --> C0
    launch -. "only launch" .-> sysproc
```

The lines without arrows inside a block only group; the arrows are the allowed direction. A crate
may skip layers downward (the domain uses `base` directly), never go up.

## The crates

| Crate | Rank | Responsibility | Uses | Holds |
| --- | --- | --- | --- | --- |
| `base` | 00 | Vocabulary with no I/O, whose one call to the system reads the monotonic clock: the errors with their named cause, `Deadline`, the `Clock` port with its two clocks, strong ids (`RequestId`, `Generation`, `JobId`), `CanonicalPath`, the units of a text position and their conversion per line | `std` | E7, E10, FM-19 |
| `sys-fs` | 10 | Owned descriptors, reading, the atomic write, never following a link, with the open flag of [`rustix`](#the-crates-from-outside) | `base` | NFR-DUR-02 |
| `sys-io` | 11 | Pipe, pseudo-terminal, waiting on a descriptor; the system calls stable `std` lacks come from [`rustix`](#the-crates-from-outside) | `base` | |
| `sys-process` | 12 | The child process from an absolute program, its process group, its end, its signals, sent through [`rustix`](#the-crates-from-outside). **The only place that creates a process** | `base`, `sys-io` | FM-05, FM-18 |
| `codec` | 13 | JSON, with [`serde_json`](#the-crates-from-outside) | `base` | |
| `rt` | 20 | The loop (a port), work classes, deadline, cancellation, generation; the model is P07 | `base` | E1 to E10, NFR-EXE-01, NFR-EXE-02 |
| `storage` | 21 | The three XDG classes, the catalog of own files, the schema version | `base`, `sys-fs`, `codec` | FM-04, FM-13, NFR-DATA-01 |
| `launch` | 30 | Launcher and trust: origin, environment, deadline, output cap, cancellation, record; the trust store through `storage` | `base`, `rt`, `storage`, `sys-io`, `sys-process` | FM-05, FM-06, FM-08, NFR-SEC-01, NFR-SEC-02 |
| `workspace` | 40 | Open and close, the generation of the workspace, the tree, file operations confined to the root | `base`, `rt`, `storage`, `sys-fs` | FR-WS, FR-FS |
| `settings` | 41 | Settings of the person and of the workspace | `storage`, `codec` | FR-SET-01 |
| `toolchain` | 42 | Rust toolchains: the installed ones, the default, the one a workspace resolves | `launch`, `storage` | FR-TC-01 |
| `terminal` | 43 | Terminal on a pseudo-terminal, through the launcher | `launch`, `sys-io` | FR-TERM-01 |
| `cargo` | 44 | The Cargo project model from `cargo metadata` | `launch`, `toolchain`, `workspace`, `codec` | FR-CARGO-01 |
| `build` | 45 | Build, run, test and check, with the diagnostics of `rustc` converted to the units of the UI | `cargo`, `launch` | FR-BLD-01 |
| `editor` | 46 | The document of each open file: text and version of record, the deltas of the UI, the proposals, the content check and the size tier, tree-sitter highlighting, the draft with a maximum delay | `storage`, `workspace`, `rt` | FR-ED, NFR-EDIT-01, NFR-DUR-01, NFR-DUR-03 |
| `lsp` | 47 | LSP client: one session per workspace root, through the launcher, the incremental sync of each document in negotiated `utf-8` positions, the diagnostics | `launch`, `codec`, `toolchain`, `cargo`, `editor` | FR-LSP-01 |
| `protocol` | 50 | The contract of P04: framing, method table, translation between the wire and the domain, wire errors | `codec`, `base`, the domain crates | FM-12, FM-23, NFR-CON-01 |
| `app` | 60 | Composition root: creates the crates' objects, injects the ports, registers the methods | all | FM-22 |

The crate of a capability of a later level (git, debugging, CMake, the C toolchains) enters under
the same rules when its level is planned. E1 to E10 are the invariants of [execution](execution.md).

**"The domain does not know the wire"** means: no domain crate sees the messages of the contract,
the method names or the wire errors, because `protocol` sits above it. JSON as a file format (the
reply of `cargo metadata`, the diagnostics of `rustc`) reaches the domain through `codec`.

## The crates from outside

The layers of the system and of the format take two crates from outside, each adopted by the
[dependency policy](../engineering/supply-chain.md#the-dependency-policy) with the first code that
needs it; their versions and licenses are in the
[inventory](../engineering/supply-chain.md#the-inventory).

**`codec` parses JSON with `serde_json`** (the maintainer's decision of 2026-12-12, P10). Its
deserializer sets its depth with `remaining_depth: 128` (`src/de.rs` of serde_json 1.0.157): 127
nested arrays or objects parse, while 128 give "recursion limit exceeded", as do 100,000 nested
arrays, with no overflow of the stack (measured on 2026-12-12 with serde_json 1.0.157). Only the
feature `unbounded_depth` lifts the limit, and Cargo unifies the features of one build
([ports and adapters](#ports-and-adapters)), so a test of `codec` at both depths fails if any
crate of the graph turns the feature on
([milestone 2](../engineering/definition-of-done.md#milestone-2-sys-fs-and-codec)).

**The system calls stable `std` lacks come from `rustix`** (the maintainer's decision of
2026-12-12, P17): the open flag `O_NOFOLLOW`
([persistence](persistence.md#writing-rules)), the signal to a process group (E8),
`kill_process_group`, which "Sends a signal to all processes in a process group"
(`src/process/kill.rs` of rustix 1.1.6), and the pseudo-terminal (FR-TERM-01), `openpt`,
`grantpt`, `unlockpt`, `ptsname` and `ioctl_tiocsctty`. Each of them is a safe function: a crate
under `#![forbid(unsafe_code)]` that calls all six builds (measured on 2026-12-12 with rustix
1.1.6 and rustc 1.100.1). `std` covers the rest: `CommandExt::process_group`, stable since 1.64.0,
and `OpenOptionsExt::custom_flags` (`library/std/src/os/unix` of std 1.100.1). One part has no
safe form: making the pseudo-terminal the controlling terminal of the shell runs `setsid` and
`TIOCSCTTY` in the child before `exec`, which needs `CommandExt::pre_exec`, an `unsafe fn`, while
`CommandExt::setsid` is nightly-only (#105376). So the crate that starts a terminal is the first
candidate for the ADR of NFR-QUA-05 (P08).

## Ports and adapters

The core crates declare the interfaces they need as traits (ports); the implementations live
outside them, with one exception: `base` holds the `Clock` port, its product adapter and its test
double (the maintainer's decision of 2026-12-11). That is how the core runs in tests without the
frontend and with deterministic time (E10): the fake clock moves only when the test says so, and a
deadline test does not sleep.

| Port | Product adapter | Test double |
| --- | --- | --- |
| `rt`: the loop | Decided with the model of `rt` (P07) | `ManualLoop` |
| `base`: `Clock` | `SteadyClock`, in `base`, over `std::time::Instant` | `FakeClock`, in `base`, behind the feature `test-support` |
| `protocol`: `Transport` | `StdioTransport`, in the core binary: standard input and output | `MemoryTransport` |

**A port is a trait object** (`dyn Trait`), the maintainer's decision of 2026-12-11. It costs one
indirection per call. A generic parameter removes that cost, but every user of the port becomes
generic and the build time grows. **Hypothesis:** the indirection is negligible beside the call it
reaches; neither cost is measured.

**The time of the core** is an `Instant` of `base`, a count of nanoseconds from one origin per
process, and only `base` builds one (the maintainer's decision of 2026-12-11):

- `std::time::Instant` has no constructor but `now()`, so a test double over it reads the real
  clock for its origin, and its values differ in every run. Whether a suspend counts as elapsed
  time is outside the project: "it is also not specified whether system suspends count as elapsed
  time or not. The behavior varies across platforms and Rust versions"
  (`library/std/src/time.rs` of Rust 1.100.1). With an instant
  of `base`, the test double starts at the same instant in every run, and the source of time
  changes in `SteadyClock` alone.
- Every `SteadyClock` counts from the one origin. Measured on 2026-12-11 with rustc 1.100.1 in a
  scratch crate: with an origin per clock, a deadline of 2 ms taken from one clock had not expired
  on a second clock 3 ms later.
- The `Clock` port is `Send + Sync`, since the work that runs outside the loop reads it to check
  its deadline (E1). Measured on 2026-12-11 with rustc 1.100.1: without them, an `Arc<dyn Clock>`
  moved into a scoped thread fails with E0277.

**The test double stays out of the product.** `FakeClock` exists only behind the feature
`test-support` of `base`, which only a `[dev-dependencies]` entry turns on (the maintainer's
decision of 2026-12-11). Cargo unifies the features of one build, so a build of the test targets,
such as `cargo clippy --all-targets` or `cargo test`, hands product code the double;
`cargo check --workspace --locked` builds no test target, and the CI runs it
([gates](../engineering/gates.md#the-ci)). Measured on 2026-12-11 with Cargo 1.100.1, with a
second crate whose library names `FakeClock` and whose dev-dependency on `base` turns the feature
on: `cargo clippy --workspace --all-targets` and `cargo test --workspace` pass, and
`cargo check --workspace` fails with E0433 and E0425.

## Extensions

An extension adds a behavior to a capability through a port that capability declares, with no
change to the crate of the port. It is neither the product adapter of an I/O port, which lives in
the core binary ([ports and adapters](#ports-and-adapters)), nor a new capability, which is a crate
in `crates/` ([the crates](#the-crates)).

- **Each extension is a crate,** in `extensions/<crate>/<extension>/`: `<crate>` is the crate whose
  port it implements, and `<extension>` names what it adds. Its package is
  `kinein-ext-<crate>-<extension>`. A crate reaches only the public items of another, so the
  extension never reaches the private items of the crate it extends: the compiler keeps that crate
  closed for modification.
- **Its rank** is above every crate it uses and below `app`, by the rule of the ranks.
- **`app` registers it,** in one section that lists the extensions in the order they entered, each
  registration under the comment of the [code standard](../engineering/code-standard.md#comments).
- **No extension on a path that runs per byte or per character.** Measured on 2026-12-11 with
  Rust 1.100.1, in a scratch workspace, 400 million calls each: a small function of another crate
  took the time of the same function in the calling crate (260 ms, inlined with `lto` off, thin
  and fat), and a call through a `dyn` port to another crate took 436 ms, and 529 to 544 ms with
  `lto = "fat"`. Such a path uses a generic port, or stays in the capability.
- **The first extension of a crate creates its port,** as a port is born at its second occurrence,
  and `extensions/` is born with the first extension.

## Inside a crate: file roles

A crate divides further, file by file, into an orchestrator, coordinators and specialists, under
the rule between crates: a file uses only files below it. The roles, what each file declares, the
diagrams of every crate and how review judges one responsibility are in
[file roles](file-roles.md).

## The directories

```text
crates/<crate>/Cargo.toml     the manifest, with the rank under [package.metadata.kinein]
crates/<crate>/src/lib.rs     the public API: the only items other crates reach
crates/<crate>/src/           the implementation; unit tests in a `#[cfg(test)]` module
crates/<crate>/tests/         the integration tests of the crate's public API
extensions/<crate>/<ext>/     an extension of <crate>, a crate with the same layout
tools/<tool>/                 a tool of the project written in Rust, such as the gate of file roles
```

The package is `kinein-<crate>` and the library `kinein_<crate>`; `sys-process` is
`kinein-sys-process`. A tool is the package `kinein-tool-<tool>`, with rank 90: above `app`, so no
crate of the product can depend on it.

## What enforces each rule

| Rule | Mechanism | State |
| --- | --- | --- |
| A crate uses only what its manifest declares | Cargo and `rustc`: an undeclared crate does not resolve | By construction |
| Dependencies only on a lower rank: no cycle, no going up | The check of the crate graph over `cargo metadata` | To be written, with measured effectiveness |
| `sys-process` only for `launch` | The same check | Same |
| No Slint in the core (NFR-ARCH-01) | The same check | Same |
| Process creation only in `sys-process` | Clippy, `disallowed_methods` | To be configured and measured |
| Threads only inside `rt` | Clippy, `disallowed_methods` on the thread-creating functions | Proposal, with P07 |
| The domain does not know the wire | `protocol` has a higher rank than the domain | By the rank check |
| An extension reaches only the public API of the crate it extends | `rustc`: visibility across crates | By construction |
| File roles: declarations, direction between files, diagrams and one responsibility per file | The gate of file roles and review ([file roles](file-roles.md#what-enforces-each-rule)) | Approved, to be written |

## Against over-engineering

Eighteen crates look like many for a core that does not exist yet. Each one is in the table
because a known failure mode asks for that boundary, but **a crate is born only with its first
code**: no empty crate enters the workspace. If two crates always change together, they are one,
and they merge. The same holds for files: a coordinator or a port without a second user is not
created.

[visibility]: https://doc.rust-lang.org/reference/visibility-and-privacy.html
[resolver]: https://doc.rust-lang.org/cargo/reference/resolver.html
[manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html
