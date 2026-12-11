# Building blocks

Owner: which crates the core has, what each one does, who may use whom, how the files inside a
crate are ranked, and what enforces it. The processes and who decides what are in
[context](context.md).

State: the decomposition into these modules was approved by the maintainer on 2026-11-25, and the
file roles on 2026-11-23; their form as crates of a Cargo workspace waits for the maintainer's
review. No crate exists yet. The inside of `rt` and of `protocol` waits for P07 and P04; this
page fixes only their boundary.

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
   (**proposal**, for the maintainer's approval with the workspace). `[package.metadata]` "is
   completely ignored by Cargo and will not be warned about" ([manifest][manifest]): with
   `rank = 0` there, `cargo check` gives no warning and `cargo metadata` reports
   `{"kinein": {"rank": 0}}` (measured on 2026-12-11 with Cargo 1.100.1). A check over
   the output of `cargo metadata`, with every kind of dependency (normal, build and dev), rejects an
   edge to an equal or higher rank: with every edge going down, a cycle is impossible, and so is
   going up a layer.
3. **A restricted crate.** `sys-process`, which creates processes, may be a dependency only of
   `launch`.
4. **Inside a crate**, Clippy rejects a call to a system function outside its place; the first
   list is process creation ([static analysis](../engineering/static-analysis-and-supply-chain.md)).

Items 2 and 3 are one check, not yet written, with mutants that must fail it: a cycle through a
dev-dependency, an edge going up, an edge within one rank, and `sys-process` used by another crate.

## The layers

The rank is one number per crate. The blocks of ten are only for reading: the rule is "depends
only on a lower rank".

```mermaid
flowchart TB
    bin["kinein-core binary<br/>main, the product adapters of the ports"]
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
| `base` | 00 | Vocabulary with no I/O: the errors with their named cause, `Deadline`, the `Clock` port, strong ids (`RequestId`, `Generation`, `JobId`), `CanonicalPath`, the units of a text position and their conversion per line | `std` | E7, E10, FM-19 |
| `sys-fs` | 10 | Owned descriptors, reading, the atomic write, never following a link | `base` | NFR-DUR-02 |
| `sys-io` | 11 | Pipe, pseudo-terminal, waiting on a descriptor; the system calls stable `std` lacks come from P17 | `base` | |
| `sys-process` | 12 | The child process from an absolute program, its process group, its end, its signals (P17). **The only place that creates a process** | `base`, `sys-io` | FM-05, FM-18 |
| `codec` | 13 | JSON, with the crate of P10 | `base` | |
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

## Ports and adapters

The core crates declare the interfaces they need as traits (ports); the implementations live
outside them. That is how the core runs in tests without the frontend and with deterministic time
(E10): the fake clock moves only when the test says so, and a deadline test does not sleep.

| Port | Product adapter (core binary) | Test double |
| --- | --- | --- |
| `rt`: the loop | Decided with the model of `rt` (P07) | `ManualLoop` |
| `base`: `Clock` | `SteadyClock`, over `std::time::Instant` | `FakeClock` |
| `protocol`: `Transport` | `StdioTransport`, standard input and output | `MemoryTransport` |

**The form of a port is the maintainer's choice.** Recommendation: a trait object (`dyn Trait`).
It costs one indirection per I/O event, which is negligible there. A generic parameter removes the
cost, but every user of the port becomes generic and the build time grows.

## Inside a crate: file roles

A crate divides further, file by file, into three roles. The rule is the one between crates: a file
uses only files below it, so the dependencies go down and there is no cycle. This is the *uses
hierarchy* (Parnas, "Designing Software for Ease of Extension and Contraction", *IEEE Transactions
on Software Engineering* SE-5(2), 1979), applied to the files of one crate.

```mermaid
flowchart TD
    O["orchestrator<br/>conducts the context of the crate<br/>with finished pieces, no specialized work"]
    O --> CA["coordinator<br/>the same, for one subcontext"]
    O --> S3["specialist<br/>one responsibility"]
    CA --> S1["specialist"]
    CA --> S2["specialist"]
    S1 --> S2
```

- **A file never calls the file that commands it**; results go up as return values.
- **A coordinator is born when the direct command of the orchestrator grows, never before**, as a
  port is born at its second occurrence. The number of direct subordinates that calls for one is
  measured once there is code.
- **An orchestrator that commands every specialist of its context alone is a god file:** the
  bloated controller of GRASP (Larman, *Applying UML and Patterns*, 3rd edition, 2004, chapter 17,
  "Controller"; NOT VERIFIED against the book text).
- **No line cap**, per file or per function: a specialist is as long as its responsibility. Per
  function, Clippy's cognitive complexity, with the threshold of the
  [code standard](../engineering/code-standard.md).
- **A large file is organized.** Above 200 lines of code, its module documentation (`//!`) has a
  `Layout:` field (each section, what it does, whom it talks to), the body a divider per section,
  and the owning document its Mermaid diagram. An orchestrator or a coordinator names the files it
  commands, and the owning document has their diagram.
- **Before a file is written**, its role and the file that commands it are decided.

## The directories

```text
crates/<crate>/Cargo.toml     the manifest, with the rank under [package.metadata.kinein]
crates/<crate>/src/lib.rs     the public API: the only items other crates reach
crates/<crate>/src/           the implementation; unit tests in a `#[cfg(test)]` module
crates/<crate>/tests/         the integration tests of the crate's public API
```

The package is `kinein-<crate>` and the library `kinein_<crate>`; `sys-process` is
`kinein-sys-process`.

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
| File roles: the declared role and commander against the real `use` items, the downward direction, `Layout:` and the diagram | A gate in the CI, with a corpus and measured effectiveness | Approved, to be written |
| One responsibility per file | No tool decides it | Review |

## Against over-engineering

Eighteen crates look like many for a core that does not exist yet. Each one is in the table
because a known failure mode asks for that boundary, but **a crate is born only with its first
code**: no empty crate enters the workspace. If two crates always change together, they are one,
and they merge. The same holds for files: a coordinator or a port without a second user is not
created.

[visibility]: https://doc.rust-lang.org/reference/visibility-and-privacy.html
[resolver]: https://doc.rust-lang.org/cargo/reference/resolver.html
[manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html
