# External processes

Owner: the life of every process the core creates, from the launch request to its end, and the
life of an LSP session. How a process is born and which workspace may start one are in
[processes and trust](processes-and-trust.md); the cause each failure names, in
[failures](failures.md#external-processes).

## The life of an external process

The launcher runs this machine for every process it creates, and stops a process by its group (E8).
A cell with "—" keeps the state and records the event.

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> Running: allowed
    Requested --> Refused: refused by origin and trust
    Requested --> Failed: exec failed
    Requested --> Ended: cancel or deadline
    Running --> Ended: exited
    Running --> Stopping: stop, cancel, deadline or cap
    Stopping --> Stopping: kill, or grace expired: SIGKILL
    Stopping --> Ended: exited
    Refused --> [*]
    Failed --> [*]
    Ended --> [*]
```

| State | allowed | refused | exec failed | exited | stop | cancel, deadline, cap | kill or grace expired |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Requested | Running | Refused, `WorkspaceUntrusted` | Failed, with the system error | — | — | Ended, `RequestCancelled` or `DeadlineExceeded` | — |
| Running | — | — | — | Ended, with the exit status | Stopping, `SIGINT` to the group | Stopping, `SIGTERM` to the group, with `RequestCancelled`, `DeadlineExceeded` or `OutputCapExceeded` | — |
| Stopping | — | — | — | Ended, with the cause of the stop | — | — | Stopping, `SIGKILL` to the group |
| Refused, Failed, Ended | — | — | — | — | — | — | — |

- **stop** and **kill** are the person's gestures on a program they run; **cap** is only for output
  the core parses, while output the person reads keeps its end instead.
- **Acceptance:** a table test with fake tools drives every cell; a fake tool that ignores `SIGTERM`
  ends by `SIGKILL` after the grace time; a mutant that skips the group or the `SIGKILL` fails it.

## The LSP session

One session per root (FR-LSP-01), with the states of the IntelliJ IDEA 2026.3 LSP client
(`LspServerState`): a session that ended unexpectedly is not restarted on its own
(`LspClientManagerImpl.handleServerStop`), and the person restarts it (`RestartLspServerAction`).
A crash is an end that no shutdown asked for; a cell with "—" keeps the state and records the event.

```mermaid
stateDiagram-v2
    [*] --> Initializing
    Initializing --> Running: initialized
    Initializing --> Terminated: crash
    Running --> Terminated: crash
    Initializing --> Restarting: restart
    Running --> Restarting: restart
    Restarting --> Initializing: exited or crash
    Terminated --> Initializing: restart
    Initializing --> Stopping: stop
    Running --> Stopping: stop
    Restarting --> Stopping: stop
    Terminated --> Stopped: stop
    Stopping --> Stopped: exited or crash
    Stopped --> [*]
```

| State | initialized | crash | restart | stop | exited |
| --- | --- | --- | --- | --- | --- |
| Initializing | Running | Terminated | Restarting | Stopping | — |
| Running | — | Terminated | Restarting | Stopping | — |
| Restarting | — | Initializing | — | Stopping | Initializing |
| Terminated | — | — | Initializing | Stopped | — |
| Stopping | — | Stopped | — | — | Stopped |
| Stopped | — | — | — | — | — |

- **restart** comes from the person or from a change of the workspace's toolchain, whose
  rust-analyzer is another binary. **Restarting** and **Stopping** send `shutdown` and `exit` (LSP
  3.17), and a server that does not end is stopped by its machine. **Initializing** reopens each
  open document at its current version.
- **Acceptance:** a table test with a fake server drives every cell; a mutant that restarts a
  Terminated session on its own fails it.
