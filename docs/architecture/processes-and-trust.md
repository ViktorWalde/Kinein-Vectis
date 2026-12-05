# Processes and trust

Owner: how an external process is born, what an untrusted workspace may do, the paths by which a
workspace can run its own code, and the life of a process and of an LSP session. It prevents
[FM-05, FM-06 and FM-18](../risks/failure-modes.md).

## The launcher

The launcher, designed by the maintainer, is the only path that creates a process in the core:
`std::process::Command`, `CommandExt::exec`, a pseudo-terminal, any `fork`, `exec*` or `posix_spawn*`. The launch request carries, by type:

| Field | Why |
| --- | --- |
| Origin of the program: detected by the IDE, defined by the workspace, or a tool configured by the workspace | Trust is decided by the origin (FM-05) |
| Program, arguments, directory and environment (allow list) | An inherited environment leaks secrets and configuration |
| Deadline, mandatory | FM-08 |
| Output cap, mandatory, and whether the core parses the output or the person reads it | Past the cap, the first is stopped and the second keeps its end ([failures](failures.md#external-processes)) |
| Cancellation, and how the person stops it | E2 and E8 of [execution](execution.md#invariants) |

```mermaid
flowchart LR
    CALLER["domain crate"] -->|"launch request: origin, program,<br/>args, env, deadline, cap"| LAUNCH["launch"]
    LAUNCH --> TRUST{"origin allowed<br/>without trust?"}
    TRUST -->|"no, and the workspace is untrusted"| REFUSE["typed refusal<br/>WorkspaceUntrusted"]
    TRUST -->|"yes, or the workspace is trusted"| SPAWN["sys-process<br/>absolute program, own group"]
```

- **The program is an absolute path** (CWE-426). "If `program` is not an absolute path, the `PATH`
  environment variable will be searched in an OS-defined way" ([Command](https://doc.rust-lang.org/std/process/struct.Command.html)), and an empty
  entry of `PATH` means the current directory ([environ(7)](https://man7.org/linux/man-pages/man7/environ.7.html)), here the workspace.
  Detection resolves each program and skips an empty or relative entry of `PATH` and a directory
  inside the workspace.
- **An operand from the workspace is never an option** (CWE-88): a path goes absolute; a branch or a
  revision goes after `--end-of-options` ([gitcli](https://git-scm.com/docs/gitcli)); a tool with no such marker never
  receives one.
- **A program the workspace names belongs to the workspace**, wherever it is named: a toolchain of
  `rust-toolchain.toml`, a program of `.cargo/config.toml`, a command of `rust-analyzer.toml`, the
  configuration of git, and from the C level a compiler of a CMake preset or a toolchain file.
- **An `exec` failure** returns as a typed error with the system error, with no abort (FM-18):
  `spawn` "returns an `io::Error` if the child process could not be spawned" ([Command](https://doc.rust-lang.org/std/process/struct.Command.html)).
- **Every launch is recorded at its final state**: program, origin, decision, duration, exit status
  and deadline (NFR-SEC-02). The tests also go through the launcher, with fake tools.

**What enforces "only the launcher creates processes":** Clippy's `disallowed_methods`, allowed only
in `sys-process`, which only `launch` may depend on ([building blocks](building-blocks.md#what-enforces-each-rule)).
A lint sees only the project's own code: a dependency that creates processes is refused, or its use
goes through the launcher ([supply chain](../engineering/static-analysis-and-supply-chain.md)).

## The restricted mode

A workspace without trust: browsing, editing, searching and highlighting work, and nothing the
workspace defines runs. RustRover 2026.3 calls it safe mode: "Cargo importing is disabled. As a
result, build scripts and macros are not executed", "The Rust compiler (rustc) is disabled", and
Cargo Check, Clippy and Rustfmt are disabled ([project security](https://www.jetbrains.com/help/rust/project-security.html)).

| Capability | Without trust | With trust |
| --- | --- | --- |
| Read, navigate, edit, search, highlight | Yes | Yes |
| rust-analyzer | Does not start | Starts with the toolchain of the workspace |
| Cargo: project model, build, run, test, check, format, Clippy | Asks for trust on the gesture | Yes |
| The toolchain the workspace names | Shown as written in its file; never resolved by running a tool in the workspace | Resolved and used |
| Git | Off, with a notice | Yes |
| Terminal | Asks for trust on the gesture | Yes |

- **rust-analyzer needs trust.** Its manual states that it "assumes that all code is trusted":
  build scripts and procedural macros run by default, and `.cargo/config` and `rust-toolchain.toml`
  "can override `rustc` with an arbitrary executable" ([security](https://rust-analyzer.github.io/book/security.html)). Its VS Code
  extension declares `"untrustedWorkspaces": { "supported": false }`, and the Restricted Mode of
  Zed keeps "Language servers from being installed and spawned" ([worktree trust](https://zed.dev/docs/worktree-trust)).
- **The terminal** asks for trust, as in VS Code: a shell can run code of the workspace when it
  starts ([Workspace Trust](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust)). Its environment is the person's, not the allow list.
- **The rule lives in the launcher**: the core refuses, not the frontend (FM-14). Trust stays in the
  person's global state, by the canonical root, with the trusted folders (RustRover's Trusted Locations).

## The hostile project

A fixture with a mark on every path by which a Rust workspace can run its own code. Opening it,
each automatic request of the frontend and opening a file of each language leave zero marks
(NFR-SEC-01), and a mutant that removes the guard of the launcher fails the test.

| Path | Runs when | Source |
| --- | --- | --- |
| `build.rs` of a member | A build, check or test; rust-analyzer | "Cargo will compile a build script into an executable" and "run the script" ([build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)) |
| A procedural macro of a member | Any compilation; rust-analyzer | "Procedural macros run during compilation" ([procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)) |
| `.cargo/config.toml` in the root or a parent: `build.rustc`, `build.rustc-wrapper`, `target.<tuple>.runner` | A Cargo command that runs `rustc` or runs a binary | [Cargo configuration](https://doc.rust-lang.org/cargo/reference/config.html) |
| `rust-toolchain.toml` with a `path` toolchain | Any tool resolved through rustup in the workspace | "The `path` setting allows a custom toolchain to be used" ([overrides](https://rust-lang.github.io/rustup/overrides.html)) |
| `rust-toolchain.toml` naming a toolchain that is not installed | The same; rustup downloads it by default (`RUSTUP_AUTO_INSTALL`, default 1) | [environment variables](https://rust-lang.github.io/rustup/environment-variables.html) |
| `rust-analyzer.toml` with `check.overrideCommand` or `cargo.buildScripts.overrideCommand` | rust-analyzer | [configuration](https://rust-analyzer.github.io/book/configuration.html) |
| `.git/config`: `core.fsmonitor`, `core.hooksPath`, filters | Git (N1) | `git-config` |
| A program named like a tool in the workspace, reached through `PATH` | Detection | [environ(7)](https://man7.org/linux/man-pages/man7/environ.7.html) |
| `.kinein/` with a setting of the person's scope (trust, network) | Opening | [persistence](persistence.md#three-classes-plus-the-build-tree) |

## The workspace and its trust

One core process holds one workspace. Trust goes only from restricted to trusted while the
workspace is open, as in IntelliJ IDEA 2026.3 (`TrustedProjectsListener`: "the vice versa is not
possible"). A cell with "—" keeps the state and records the event.

```mermaid
stateDiagram-v2
    [*] --> Opening
    Opening --> Trusted: opened, trust stored
    Opening --> Restricted: opened, no trust stored
    Restricted --> Trusted: grant
    Trusted --> Trusted: revoke, applies at the next opening
    Opening --> Closing: close
    Restricted --> Closing: close
    Trusted --> Closing: close
    Closing --> Closed: closed
    Closed --> [*]
```

| State | opened | grant | revoke | close | closed |
| --- | --- | --- | --- | --- | --- |
| Opening | Trusted when the person's state trusts the root or a trusted folder holds it; otherwise Restricted | — | — | Closing | — |
| Restricted | — | Trusted | — | Closing | — |
| Trusted | — | — | Trusted; the removal is stored for the next opening | Closing | — |
| Closing | — | — | The removal is stored for the next opening | — | Closed |
| Closed | — | — | — | — | — |

- **grant** starts the LSP session and the gestures of the restricted mode. The person sees the trust
  state at every change and, after a revoke, that it applies at the next opening.
- **close** saves every document with unsaved edits, cancels the jobs and stops the LSP session;
  **closed** comes when all have ended, and the core process shuts down.
- **Acceptance:** a table test drives every cell; a mutant that lets revoke leave Trusted, or grant
  skip the start of the session, fails it.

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

- **restart** comes from the person or from a change of the workspace's toolchain, whose rust-analyzer
  is another binary. **Restarting** and **Stopping** send `shutdown` and `exit` (LSP 3.17), and a
  server that does not end is stopped by its machine. **Initializing** reopens each open document at
  its current version.
- **Acceptance:** a table test with a fake server drives every cell; a mutant that restarts a
  Terminated session on its own fails it.
