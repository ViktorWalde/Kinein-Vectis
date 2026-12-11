# base

Owner: the files of the crate `kinein-base`, the responsibility and the role of each one, and the
diagrams of each responsibility ([file roles](../architecture/file-roles.md#the-diagrams)). What
the crate holds, its rank and who may use it are in
[building blocks](../architecture/building-blocks.md#the-crates); the criteria it meets, in
[milestone 1](../engineering/definition-of-done.md#milestone-1-the-workspace-and-base).

State on 2026-12-11: the crate holds the causes of an interruption and the ids. `Deadline`, the
`Clock` port and the units of a text position enter with the rest of milestone 1. The diagrams
below are written by hand: the gate of file roles, which writes the file graph and the item graphs
from the code, enters with the second crate
([what enforces each rule](../architecture/file-roles.md#what-enforces-each-rule)).

## The files

| File | Role | Responsibility | Criticality |
| --- | --- | --- | --- |
| `crates/base/src/lib.rs` | Orchestrator | The public API of base, the vocabulary with no I/O that every crate shares | data, degraded |
| `crates/base/src/cause.rs` | Specialist | Why a request ends without its result, one named cause for each reason | degraded |
| `crates/base/src/id.rs` | Specialist | The identity of a request, of a job and of a generation, each a type of its own | data |

- **`cause.rs`** holds `Interruption`, with `DeadlineExceeded` and `RequestCancelled`: two causes,
  neither of them "stale" (E7 of [execution](../architecture/execution.md#invariants);
  [FM-19](../risks/failure-modes.md)). A wrong cause misleads the person and loses nothing, hence
  `degraded`.
- **`id.rs`** holds `RequestId`, `JobId` and `Generation`. A `Generation` starts at `FIRST` and
  moves only to its successor, so the result of an older generation is told apart and never
  applied (E6; [FM-10](../risks/failure-modes.md)). A defect there applies a stale result to the
  text of a document, hence `data`. The form of a request id on the wire is decided with the
  contract (P04); `RequestId` is the id inside the core.

## The file graph

```mermaid
flowchart TD
    lib["crates/base/src/lib.rs<br/>The public API of base, the vocabulary with no I/O that every crate shares<br/>data, degraded"]
    cause["crates/base/src/cause.rs<br/>Why a request ends without its result, one named cause for each reason<br/>degraded"]
    id["crates/base/src/id.rs<br/>The identity of a request, of a job and of a generation, each a type of its own<br/>data"]
    lib --> cause
    lib --> id
```

## The flow of lib.rs

`lib.rs` calls no function: it declares its modules private and re-exports their public items,
`Interruption`, `RequestId`, `JobId` and `Generation`. Its flow is that list; it gets a
`sequenceDiagram` with its first call.

## The item graph of cause.rs

```mermaid
flowchart LR
    interruption["Interruption"]
    display["impl Display for Interruption"]
    error["impl Error for Interruption"]
    display --> interruption
    error --> interruption
```

## The item graph of id.rs

```mermaid
flowchart LR
    request["RequestId"]
    request_new["RequestId::new"]
    job["JobId"]
    job_new["JobId::new"]
    generation["Generation"]
    first["Generation::FIRST"]
    next["Generation::next"]
    request_new --> request
    job_new --> job
    first --> generation
    next --> generation
```

## NOT VERIFIED

- That the gate of file roles, when it is written, generates these graphs as written here.
