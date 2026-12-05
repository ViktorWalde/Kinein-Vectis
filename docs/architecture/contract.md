# Contract

Owner: the contract between the frontend and the core, what holds of it before its ADR, how it
changes, and the life of the core process.

## The contract

The maintainer designs the contract by ADR before the `protocol` crate (P04 in the
[pending decisions](../risks/pending-decisions.md)); the editing protocol (P05) is part of it.

What holds whatever the ADR decides:

- **A single source** for the shape of every message, with both sides checked against it
  (NFR-CON-01; [FM-12](../risks/failure-modes.md)). Both sides are Rust, so the single source can
  be code both binaries compile; the two binaries can still come from different builds, which the
  protocol version detects.
- **Every request** has an id, a deadline and cancellation ([execution](execution.md); NFR-EXE-02).
- **Only intent, deltas and facts cross it:** the frontend sends the person's intent and the edit
  deltas, and the core sends facts ([context](context.md#what-each-component-decides)).
- **The protocol version** is the version of the contract; the core reports the version it
  implements, and what a side does with another version is decided with P04.
- **The channel** is the standard input and output of the core, the child process the frontend
  starts (`StdioTransport`, [building blocks](building-blocks.md#ports-and-adapters)). The core
  accepts no connection (NFR-SEC-03); a command-line client is decided with P04.

```mermaid
flowchart LR
    ADR["ADR of the contract<br/>P04, with P05"] --> SRC["single source<br/>of the shapes"]
    SRC -->|"contract test"| CORE["core"]
    SRC -->|"contract test"| FRONT["frontend client"]
```

## Changing the contract

1. **Only through an ADR** in [decisions](../decisions/), approved by the maintainer.
2. **The contract comes before the code:** the contract test changes in the same commit as the
   contract.
3. **Both sides change together:** a method or a field changed on one side only fails the build or
   the contract test (NFR-CON-01).

## The core process

The frontend starts the core and runs this machine, as the window of VS Code 1.148.0 runs the one of
its extension host (`ExtensionHostCrashTracker`). A crash is an end of the process that no shutdown
asked for, or a start that fails. A cell with "—" keeps the state and records the event.

```mermaid
stateDiagram-v2
    [*] --> Starting
    Starting --> Running: initialized
    Starting --> Starting: crash, under the limit
    Running --> Starting: crash, under the limit
    Starting --> Terminated: crash, at the limit
    Running --> Terminated: crash, at the limit
    Starting --> Stopping: shutdown
    Running --> Stopping: shutdown
    Terminated --> Starting: restart by hand
    Terminated --> Stopped: shutdown
    Stopping --> Stopped: exited, crash or deadline
    Stopped --> [*]
```

| State | initialized | crash | deadline | shutdown | exited | restart |
| --- | --- | --- | --- | --- | --- | --- |
| Starting | Running | Starting, or Terminated at the limit | As a crash, after stopping the process group | Stopping | — | — |
| Running | — | Starting, or Terminated at the limit | — | Stopping | — | — |
| Stopping | — | Stopped | Stopped, after stopping the process group | — | Stopped | — |
| Terminated | — | — | — | Stopped | — | Starting |
| Stopped | — | — | — | — | — | — |

- **The limit:** the core restarts on its own while the crashes of the last 5 minutes, this one
  included, are fewer than 3 (`_CRASH_LIMIT = 3`, `_TIME_LIMIT` of 5 minutes). At the third, the
  state is Terminated, and only the person's restart starts the core again.
- **Deadlines:** the start and the shutdown each have one, a parameter of the frontend client.
- **After a restart** the frontend opens the workspace again, the core restores the drafts
  (NFR-DUR-01), and the frontend replays the deltas the core did not acknowledge (P05).
- **What the person sees:** a notice at each restart on its own; at Terminated, that the core ended
  unexpectedly 3 times within 5 minutes, with the restart action.
- **Acceptance:** a table test with a fake core and a clock the test controls drives every cell,
  and the limit at the second and third crash within 5 minutes and at a third crash after them; a
  mutant that changes one cell or the limit fails it.
