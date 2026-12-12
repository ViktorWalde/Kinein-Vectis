# Threat model

Owner: what the IDE protects, from whom and across which boundary; the defense of each threat, by
STRIDE, with the owner of its rule; and the risks the IDE accepts. The rule of each defense lives in
its owner, linked in the last column.

## What is protected

| Asset | The threat to it |
| --- | --- |
| The person's machine and account | Code of the workspace that runs without the person's decision |
| The person's files and typed text | A write the person did not ask for; a loss (NFR-DUR-01) |
| Secrets: the environment, keys, credentials | Leaving through a process, a record or the network |
| Privacy | A connection the person did not ask for (NFR-PRIV-01) |
| The core's own state: trust, drafts, settings | Read or changed by another user; changed by the workspace |
| What the person reads before trusting | Code that appears to say something it does not |
| The machines that build the IDE | Code of a dependency that runs at build time |

## Adversaries

| Adversary | Reaches the IDE through |
| --- | --- |
| A hostile workspace, such as a cloned repository | Its files, `.git/`, `.kinein/`, `Cargo.toml`, `build.rs`, procedural macros, `.cargo/config.toml`, `rust-toolchain.toml`, `rust-analyzer.toml` |
| The hostile content of a file | The parsers of the core and of rust-analyzer, and the views of the frontend |
| A tool or rust-analyzer that misbehaves | Its output and its messages |
| Another user of the machine | The directories of the core |
| A dependency of the IDE, or an action of its CI, changed upstream | The build of the IDE and the binary it ships |

What is out of scope, and why, is in [the accepted risks](#accepted-risks).

## Trust boundaries

```mermaid
flowchart LR
    PERSON["person"] -->|gesture| UI["frontend"]
    UI <-->|"stdin and stdout, the contract"| CORE["core"]
    subgraph WS["workspace: untrusted until the grant"]
        FILES["files, .git, .kinein, Cargo.toml,<br/>.cargo/config.toml, rust-toolchain.toml"]
    end
    FILES -->|"read and parsed"| CORE
    FILES -->|"read, built, run"| RA["rust-analyzer"]
    CORE -->|"launcher: origin and trust"| TOOLS["tools"]
    CORE -->|launcher| RA
    TOOLS -->|"output, capped"| CORE
    CORE --> STATE["state, drafts, trust<br/>XDG directories"]
    OTHER["another user"] -.->|"blocked by the file modes"| STATE
```

## The workspace and the core

| Threat | STRIDE | Defense | Owner |
| --- | --- | --- | --- |
| A file of the workspace runs code at the opening or at a request of the frontend: a build script, a procedural macro, a program of `.cargo/config.toml`, a toolchain of `rust-toolchain.toml`, a command of `rust-analyzer.toml`, the `fsmonitor` and hooks of git | E | Nothing the workspace defines runs before trust; the launcher decides by origin | NFR-SEC-01, [hostile project](processes-and-trust.md#the-hostile-project) |
| `rust-toolchain.toml` names a toolchain that is not installed, and rustup downloads it | I, E | No tool runs in the workspace without trust; nothing is downloaded without a gesture | FR-TC-01, NFR-PRIV-01 |
| A program planted in the workspace runs through an empty or relative entry of `PATH` | S, E | The launcher runs only an absolute path | [launcher](processes-and-trust.md#the-launcher) |
| A file or branch name is read as an option (`--upload-pack=...`) | E | An operand from the workspace is never an option | [launcher](processes-and-trust.md#the-launcher) |
| `.kinein/` grants trust, turns on the network, moves the drafts or turns a defense off | T, E | A setting of the person's scope in `.kinein/` is ignored, with a notice | [persistence](persistence.md#three-classes-plus-the-build-tree), FR-SET-01 |
| A shell opened in the root runs code of the workspace when it starts | E | In the restricted mode, the terminal asks for trust | [restricted mode](processes-and-trust.md#the-restricted-mode), FR-TERM-01 |
| The person reads code that appears to say something else (Trojan Source) and grants trust | S | Bidirectional controls and invisible characters are marked; in the restricted mode, so is every character outside ASCII | [text and positions](text-and-positions.md#invisible-and-bidirectional-characters), FR-ED-05 |
| A file the core owns in the workspace (`.kinein/`) is a link to a file outside it | T | An own file is never written through a link | [writing rules](persistence.md#writing-rules) |
| A manifest, a configuration or a source file is malformed, deeply nested or huge | D | A fuzz target per parser; the depth limit of `serde_json` ([building blocks](building-blocks.md#the-crates-from-outside)), criterion M2-3 of [milestone 2](../engineering/definition-of-done.md#milestone-2-sys-fs-and-codec); the size tiers (NFR-EDIT-03) | [failures](failures.md) |
| A loop of links, or a link out of the root, makes a scan endless | D | Every request has a deadline and cancellation (FR-CORE-02) | [execution](execution.md#invariants) |

- **Trust is never read from the workspace.** Only the person's gesture grants it, through the
  frontend, and the core stores it in the person's state.
- **The terminal:** the safe mode of RustRover 2026.3 does not list the terminal among its limits
  ([project security](https://www.jetbrains.com/help/rust/project-security.html)); the core follows
  the Restricted Mode of VS Code, which blocks it
  ([restricted mode](processes-and-trust.md#the-restricted-mode)).

## The core and its processes

| Threat | STRIDE | Defense | Owner |
| --- | --- | --- | --- |
| The core connects to the network | I | Zero telemetry, and no connection without the person's gesture | NFR-PRIV-01 |
| A secret of the environment reaches a tool or a record | I | The environment comes from an allow list; no secret is recorded | [launcher](processes-and-trust.md#the-launcher), NFR-OBS-01 |
| A tool writes without end, or never ends | D | The output cap: past it, a tool whose output the core parses is stopped, and a process the person reads keeps only its end; the deadline, with the signals of E8 to the process group | [life of a process](external-processes.md#the-life-of-an-external-process), [failures](failures.md#external-processes) |
| Which process ran, from where and why is unknown | R | Every launch is recorded with the program, the origin and the trust decision | NFR-SEC-02 |
| rust-analyzer runs build scripts and procedural macros, and the project's configuration can replace `rustc` | E | rust-analyzer starts only with trust | [restricted mode](processes-and-trust.md#the-restricted-mode) |
| A language server sends a malformed message | T, D | Never applied, not even in part; a fuzz target of the decoder | [failures](failures.md#the-lsp-session) |

- **The allow list of the environment** keeps the configuration of the IDE out of a build and the
  secrets out of the records. It does not hide a secret from the code of a trusted workspace, which
  reads the person's files with the same rights.
- **From the C level**, clangd 22.1.2, read in its source at the tag `llvmorg-22.1.2`: it clears the
  plugins of every compiler invocation (`Compiler.cpp`, `Plugins.clear()`), and it refuses a remote
  index named by the `.clangd` of a project: "Remote index may not be specified by untrusted
  configuration" (`ConfigCompile.cpp`; measured on 2026-11-30 with the `linux+grpc` build of the
  machine of reference). Without trust, its `--query-driver` names only a compiler the IDE detected.

## The frontend and the core

| Threat | STRIDE | Defense | Owner |
| --- | --- | --- | --- |
| Another process speaks to the core | S | The only channel is the standard input and output of the child process the frontend starts; the core accepts no connection | NFR-SEC-03, [contract](contract.md#the-contract) |
| A message is malformed | T, D | Never applied, not even in part; a fuzz target of the contract | [failures](failures.md#the-frontend-and-the-core) |
| Text from outside makes the frontend connect: a remote image in a comment, shown by a hover | I | Plain text, or markdown the core reduced to no image and no HTML; the frontend opens no connection | [context](context.md#the-frontend-comes-after-the-core) |
| The frontend decides trust | E | The core refuses, not the frontend (FM-14) | [restricted mode](processes-and-trust.md#the-restricted-mode) |

## The file system and other users

| Threat | STRIDE | Defense | Owner |
| --- | --- | --- | --- |
| Another user reads the drafts, or changes the trust or a draft | I, T | Own directories are created with mode 0700, own files with 0600 | [writing rules](persistence.md#writing-rules) |
| Two cores write the state of one workspace | T | A lock on the state directory | NFR-DUR-05 |
| A corrupt draft replaces a file | T | It is moved aside and never applied | [failures](failures.md#the-file-system) |

## The build and the shipped binary

| Threat | STRIDE | Defense | Owner |
| --- | --- | --- | --- |
| A memory defect of the IDE, reached by hostile input | E | No `unsafe` in the project's own crates (NFR-QUA-05); a fuzz target per input | [silent defects](../engineering/silent-defects.md), [failures](failures.md) |
| A dependency runs code on the machine that builds the IDE: its build script ([build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)) or its procedural macros: "Procedural macros run during compilation, and thus have the same resources that the compiler has" ([procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)) | E | A new dependency only with the maintainer's approval, after reading what it runs at build time; versions and checksums pinned by `Cargo.lock` | [supply chain](../engineering/supply-chain.md) |
| A dependency or an action changes upstream | T | Pinned versions and checksums, actions pinned by commit, a read-only token | [supply chain](../engineering/supply-chain.md), [gates](../engineering/gates.md) |

## Accepted risks

- **The code of a trusted workspace** runs with the person's rights, with no sandbox, as in
  RustRover 2026.3 and VS Code. The grant of trust is the boundary.
- **rust-analyzer parses hostile source** with the person's rights, and tree-sitter, whose runtime
  is written in C, does so inside the core process. A memory defect in either runs with those
  rights. Upstream, tree-sitter runs its tests under ASan and UBSan (`sanitize.yml`); the core
  fuzzes its own use of tree-sitter.
- **A workspace file that is a link** is saved to its target, which may lie outside the workspace,
  as in IntelliJ IDEA ([writing rules](persistence.md#writing-rules)). The content is the person's.
- **Another process of the same user, root and physical access** already hold the person's rights.
- **No release is signed**, because no release exists yet.

## NOT VERIFIED

- RustRover 2026.3: how it shows a bidirectional character, and how it passes an operand to git.
- Whether RustRover passes the whole environment to Cargo.
- Whether `cargo metadata` runs `rustc`, and so the `build.rustc` of a workspace, on its way to the
  project model; FR-CARGO-01 requires trust either way.
- The escape sequences a terminal accepts (the clipboard, the title): assessed with the component of
  FR-TERM-01.
- The mode of the home directory in other distributions; Pop!_OS 26.04 sets `HOME_MODE 0750`, with a
  group of the person's own name (`USERGROUPS_ENAB yes`; `/etc/login.defs`, measured on 2026-11-30).
- The IDEs were read in their source and documentation, not observed running.
