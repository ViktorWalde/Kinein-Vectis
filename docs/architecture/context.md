# Context

Owner: the processes of the IDE, what each component decides, the direction of the dependencies,
and what the IDE exchanges with the machine around it. The inside of each component belongs to
its own owner: [execution](execution.md), [processes and trust](processes-and-trust.md),
[persistence](persistence.md), [contract](contract.md) and [editing](editing.md).

## Processes

```mermaid
flowchart LR
    PERSON["person"] -->|gestures| FRONT["frontend process<br/>Rust + Slint"]
    FRONT -->|"the contract (P04),<br/>stdin and stdout"| CORE["core process<br/>Rust"]
    CORE -->|launcher| TOOLS["tools<br/>cargo, rustc, rustfmt, Clippy, git"]
    CORE -->|"launcher, LSP client"| RA["rust-analyzer"]
    CORE -->|"guarded read and write"| FS["workspace files;<br/>own files in the XDG directories"]
```

- **The frontend and the core are separate processes.** The frontend starts the core as its child
  and speaks to it only through the [contract](contract.md), over the core's standard input and
  output. The core accepts no connection (NFR-SEC-03).
- **One core process holds one workspace** (FR-WS-01).
- **The editor component lives in the frontend process.** The core owns the text of every
  document: the frontend applies a keystroke to its copy and sends the core a versioned delta, so
  the core stays off the path from the key to the frame ([editing](editing.md)).
- **Every external program is born through the launcher**
  ([processes and trust](processes-and-trust.md)); rust-analyzer too.
- **From the C level**, the tools include CMake, the C and C++ compilers and clangd, under the
  same rules.

## What each component decides

| Component | Decides | Never decides |
| --- | --- | --- |
| Frontend views (Slint) | Presentation and the person's intent | Facts, rules, effective paths, trust |
| Frontend client (Rust) | Transport, correlation, the frontend-side deadline, the life of a response | Domain rules |
| Core transport adapter | The loop, the transport of the wire, the translation between the wire and the domain | Domain rules |
| Core domain crates | Domain rules and state, algorithms | How a process is born, where an own file lives |
| Launcher | Origin, trust, environment, deadline, output cap, process group | Domain rules |
| Persistence | Path, class and schema of each own file, durability | Domain content |
| Editor component (P06) | Cursor, selection, scroll; it applies the person's keystrokes to its copy | The version, the text of record, the file, highlighting, diagnostics |

**The frontend has no domain logic.** It shows what the core asserts and sends the person's intent;
the behavior the person sees comes from the reference IDEs
([ADR-0002](../decisions/ADR-0002-the-core-owns-the-truth.md)). Domain logic in the frontend is a
known failure mode ([FM-14](../risks/failure-modes.md)).

**The test for each function of the frontend:** *if a command-line client would need the same
logic, it belongs to the core.*

## Direction of the dependencies

```mermaid
flowchart TD
    FBIN["frontend binary"] --> FCRATES["frontend crates<br/>Slint"]
    FBIN --> CONTRACT["the single source<br/>of the contract (P04)"]
    CBIN["core binary"] --> CCRATES["core crates"]
    CCRATES --> CONTRACT
    CCRATES --> STD["std and approved<br/>dependencies, one at a time"]
    TESTS["tests"] --> CCRATES
```

| Rule | Enforced by |
| --- | --- |
| No crate of the core has Slint or a frontend crate in its dependency graph (NFR-ARCH-01) | The check of the crate graph ([building blocks](building-blocks.md#what-enforces-each-rule)) |
| The core is testable without the frontend and without a real loop | The tests of the core crates use the test doubles of the [ports](building-blocks.md#ports-and-adapters) |
| A dependency enters one at a time, approved | [Supply chain](../engineering/static-analysis-and-supply-chain.md) |

The crates of the core, their ranks and the check that rejects a cycle are in
[building blocks](building-blocks.md).

## The frontend comes after the core

The core comes first and passes its own tests against the reference IDEs; the frontend in Slint
comes after it, with the look of [frontend](../frontend/) and no logic that belongs to the core
([ADR-0001](../decisions/ADR-0001-rust-and-slint.md)). Until the frontend exists, a test client
over the contract drives the core.

**Text from outside the IDE reaches the person with no network access** (the maintainer's decision
of 2026-11-26). Text from a file, a tool or a language server is shown as plain text, or as
markdown that the core reduced to no image and no HTML, and the frontend opens no connection.
Acceptance: a hover over a comment with a remote image makes no connection, and a mutant that
passes the markdown through unreduced fails it.

## On the machine

| What | Where | Owner |
| --- | --- | --- |
| The frontend and the core | Two processes of the person, the core a child of the frontend | [contract](contract.md#the-core-process) |
| The tools and rust-analyzer | Children of the core, each in its own process group | [processes and trust](processes-and-trust.md) |
| Settings, state, cache and the build tree | The workspace's `.kinein/` and the XDG directories of the person | [persistence](persistence.md) |
| Trust | The person's global state, by the root of the workspace | [processes and trust](processes-and-trust.md#the-workspace-and-its-trust) |
