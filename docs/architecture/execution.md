# Execution

Owner: where the core's work runs, who owns each piece of data, deadlines, cancellation, the
discarding of stale results, the path of a request between the crates, and the life of a job. It
is also the register of the threads.

The **design** of the execution model, threads or an asynchronous runtime, is P07
([pending decisions](../risks/pending-decisions.md)). This page holds the invariants any design
must meet and, after the approval, the design itself.

## Invariants

| # | Invariant | Holds | Enforced by |
| --- | --- | --- | --- |
| E1 | The core's loop never blocks: processes, the workspace's disk, the network and waiting on a server run outside it | FM-08; NFR-EXE-01 | A guard on the loop that fails any I/O in the tests and in the debug build |
| E2 | Every external call has a deadline and cancellation | FM-08, FM-09; NFR-EXE-02 | The type of a work request requires a deadline; a test with a hung tool |
| E3 | Each piece of data has a single owner; threads exchange messages and share no mutable state | Data races and race conditions | The compiler for data races: "Safe Rust guarantees an absence of data races", but "Rust does not prevent general race conditions" ([Races][races]); ordering tests and review for the rest |
| E4 | Every thread is joined, and cancellable work observes its cancellation | A detached thread outlives its owner: "A `JoinHandle` *detaches* the associated thread when it is dropped" ([JoinHandle][joinhandle]) | Threads only in `rt` (Clippy, [building blocks](building-blocks.md#what-enforces-each-rule)); scoped threads, since "the scope guarantees all threads will be joined at the end of the scope" ([scope][scope]); review |
| E5 | A panic is a broken invariant: a panic in any thread ends the core process, and no code catches it to go on | By default a panic ends only its thread: "If the panic is not caught the thread will exit" ([std::thread][thread]), and the rest of the core would go on from an unknown state; a thread that panics while it holds a `Mutex` poisons it ([Mutex][mutex]) | The panic strategy of P08: `panic = "abort"` in the profiles of the binary, or a panic hook that records the cause and aborts. Cargo ignores the first in tests: "The rustc test harness currently requires unwind behavior" ([profiles][profiles]); so the test runs the core binary as a child process, a worker thread panics, and the core must exit, with a mutant that removes the strategy ([failures inside the core](failures.md#inside-the-core)) |
| E6 | The result of a stale generation (of the workspace, or the version of a document) is never applied | FM-10 | An ordering test with forced interleaving |
| E7 | A cancellation answers `RequestCancelled`; an expired deadline answers `DeadlineExceeded`; neither becomes "stale" | FM-19 | A deadline test |
| E8 | Stopping a process stops its process group. A cancellation by the core (a deadline, a closing workspace) sends `SIGTERM` and, after a grace time, `SIGKILL`. The person's *Stop* of a program they run sends `SIGINT`, and the person's *Kill* sends `SIGKILL` | The maintainer's decision of 2026-12-05. IntelliJ IDEA 2026.3: *Stop* is a soft kill "allowing the application to catch the `SIGINT` event", and *Kill Process* sends `SIGKILL` ([run tool window][ij-run]) | A launcher test: no process is left. Stable `std` sends only `SIGKILL`, to one child: `Child::kill` "is equivalent to sending a SIGKILL on Unix platforms" ([Child][child]), and `ChildExt::send_signal` and `send_process_group_signal` are nightly-only (`unix_send_signal`, #141975); these system calls come from `rustix` ([building blocks](building-blocks.md#the-crates-from-outside)) |
| E9 | Different resources run in parallel; the same resource (a Cargo target directory, a repository, a document) runs in series | The design of the core | A test with two pieces of work on the same resource |
| E10 | Nothing in the tests synchronizes on a fixed time | FM-16 | A fake tool with a lock the test controls |

## Threads and owners

No thread exists yet. Each thread enters this table in the same commit that creates it.

| Thread | Owns | Receives | Sends | Stops how |
| --- | --- | --- | --- | --- |
| none | | | | |

## The path of a request

The crates are those of [building blocks](building-blocks.md).

```mermaid
sequenceDiagram
    participant UI as frontend
    participant T as Transport (core binary)
    participant P as protocol
    participant D as domain (e.g. cargo)
    participant R as rt
    participant L as launch
    UI->>T: one message of the contract (P04)
    T->>P: the bytes of the message
    P->>D: typed request, no wire format
    alt state work
        D-->>P: result, on the loop
    else external work
        D->>R: work with a deadline and a generation
        R->>L: launch (origin, deadline, cap)
        L-->>R: output or typed error
        R-->>D: result on the loop, if the generation has not moved
        D-->>P: result
    end
    P-->>T: response
    T-->>UI: one message of the contract
```

What happens inside `R` and `P` (threads, queues, framing) waits for P07 and P04; the diagram
shows only who talks to whom.

## The life of a job

Every long operation is a job (FR-CORE-02), and the core runs this machine for each one. CLion
2026.3 lists the processes that run in the background and lets the person pause or cancel some of
them ([processes][clion-processes]); in Kinein every job can be cancelled. A cell with "—" keeps the
state and records the event.

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Running: start
    Running --> Running: progress
    Running --> Succeeded: result
    Running --> Failed: error
    Running --> Cancelling: cancel or deadline
    Queued --> Cancelled: cancel
    Queued --> Expired: deadline
    Cancelling --> Cancelled: ended, after a cancel
    Cancelling --> Expired: ended, after a deadline
    Succeeded --> [*]
    Failed --> [*]
    Cancelled --> [*]
    Expired --> [*]
```

| State | start | progress | result | error | cancel | deadline | ended |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Queued | Running | — | — | — | Cancelled | Expired | — |
| Running | — | Running, with the progress | Succeeded | Failed, with its cause | Cancelling | Cancelling | — |
| Cancelling | — | — | Dropped | Dropped | — | — | Cancelled or Expired, by the first of cancel and deadline |
| Succeeded, Failed, Cancelled, Expired | — | — | — | — | — | — | — |

- **start** comes when the resource of the job is free: the same resource runs in series (E9).
- **Cancelling** signals the cancellation to the work of the job and stops its processes by their
  own machine ([processes](external-processes.md#the-life-of-an-external-process)); **ended**
  comes when all of it has stopped.
- **The answer** of Cancelled is `RequestCancelled`, and of Expired `DeadlineExceeded` (E7). A
  result of a stale generation is never applied (E6).
- **What the person sees:** the running jobs with their progress and the cancel action, and the
  final state with its cause.
- **Acceptance:** a table test with a fake, hung tool drives every cell; a mutant that answers a
  cancellation as a deadline, or the reverse, fails it.

[races]: https://doc.rust-lang.org/nomicon/races.html
[joinhandle]: https://doc.rust-lang.org/std/thread/struct.JoinHandle.html
[scope]: https://doc.rust-lang.org/std/thread/fn.scope.html
[mutex]: https://doc.rust-lang.org/std/sync/struct.Mutex.html
[thread]: https://doc.rust-lang.org/std/thread/index.html
[profiles]: https://doc.rust-lang.org/cargo/reference/profiles.html#panic
[child]: https://doc.rust-lang.org/std/process/struct.Child.html#method.kill
[ij-run]: https://www.jetbrains.com/help/idea/run-tool-window.html
[clion-processes]: https://www.jetbrains.com/help/clion/working-with-processes.html
