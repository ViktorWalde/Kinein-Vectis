# Functional requirements

Owner: what the IDE does, at which level, which reference IDE each capability follows and which
test accepts it. The limits of time, memory and security are in the
[quality requirements](quality.md); the reference IDEs are listed in the
[vision and scope](../product/vision-and-scope.md#the-reference-ides).

State on 2026-12-05: no requirement is implemented, and no acceptance test cited here exists yet.

## Levels

| Level | Language | Entry criterion |
| --- | --- | --- |
| **N0** | Rust | Without it, Kinein cannot be developed in Kinein itself |
| **N1** | Rust | The rest of the daily Rust work |
| **C** | C | C work with CMake, clangd, GCC and Clang |
| **C++** | C++ | What C++ adds to the C level |
| **N2** | Rust, C and C++ | The differentiator: tool setup, embedded work, the IDE's own semantic analysis |

```mermaid
flowchart LR
    N0["N0<br/>Rust, self-hosting"] --> N1["N1<br/>daily Rust"] --> C["C"] --> CPP["C++"] --> N2["N2<br/>differentiator"]
```

The journey that defines N0: open the Kinein repository, edit, use rust-analyzer, build, run and
test with Cargo, use the terminal, restart without losing a change, and handle a missing or hung
tool. Each N0 capability names its reference with the version and the source, and its acceptance
test checks that behavior as an observable result on a fixture
([test strategy](../engineering/test-strategy.md#acceptance-against-the-reference-ide)). The
reference of a capability of a later level is checked again when its level is planned.

## N0: Kinein developed in Kinein

"RustRover" is RustRover 2026.3 and its help; "IntelliJ" is IntelliJ IDEA 2026.3, its help, or its
source (`JetBrains/intellij-community`, branch `263`) where a class is named; "CLion" is the help of
CLion 2026.3; "VS Code" is VS Code 1.148.0; "rust-analyzer" is its release `2026-11-30`.

| ID | Capability | Reference | Acceptance |
| --- | --- | --- | --- |
| FR-CORE-01 | Life cycle: answer the ping, report the protocol version, shut down cleanly | VS Code: the extension host, a separate process restarted after a crash (`ExtensionHostCrashTracker`); the [core process](../architecture/contract.md#the-core-process) | Shutdown leaves no orphan process; the states and the restart rule of the core process |
| FR-CORE-02 | Every request can be cancelled and has a deadline; a long operation is a job with progress | CLion: the processes manager lists the background processes, and some can be paused or cancelled ([processes][clion-processes]). Divergence: in Kinein every job can be cancelled | With a fake tool hung on a lock (NFR-EXE-02), cancelling ends the job with `RequestCancelled` and ends its process group; an expired deadline ends it with `DeadlineExceeded` |
| FR-WS-01 | Open, close and query the workspace; the list of recent ones | CLion: *Open* on a directory, *Recent Projects*, *Close Project*, one window per project ([opening and closing][clion-open]); in Kinein, one workspace per core process | Opening a folder without trust writes nothing in it (NFR-DATA-01); opening from the recent list reaches the same state as opening the folder |
| FR-WS-02 | Trust in the workspace: its state, the grant, the trusted folders and the restricted mode | RustRover: in safe mode "Cargo importing is disabled", "The Rust compiler (rustc) is disabled", and Cargo Check, Clippy and Rustfmt are disabled; Trusted Locations ([project security][rr-security]). IntelliJ: trust only goes from untrusted to trusted while the workspace is open (`TrustedProjectsListener`) | The [hostile project](../architecture/processes-and-trust.md#the-hostile-project) leaves zero marks (NFR-SEC-01); granting trust starts the rust-analyzer session; a trust removed applies at the next opening |
| FR-FS-01 | Read, write (with the expected content and an atomic write), create, rename, copy, move to the trash | RustRover: the setting "Move files to the bin instead of deleting permanently" ([system settings][rr-system]); IntelliJ: the file is refreshed before each write (`FileDocumentManagerImpl.doSaveDocument`) | A crash in the middle of a write leaves no partial file (NFR-DUR-02); a write over a file changed on disk since it was read becomes a conflict, not an overwrite; a deleted file goes to the trash of the [Trash Specification 1.0][trash] and can be restored from its `.trashinfo` |
| FR-FS-02 | Search the workspace and replace | IntelliJ: *Find in Files* and *Replace in Files*, with match case, words, regular expression, directory, scope and file mask ([find and replace][ij-find]) | Each option has its own test on a fixture; replace changes only the matches found; complexity test (NFR-PERF-01) |
| FR-FS-03 | An external change on disk becomes an event | RustRover: external changes are synchronized "When switching to the IDE window or opening an editor tab" ([system settings][rr-system]); IntelliJ: a document with no unsaved edit reloads in silence, and one with unsaved edits gets a conflict (`FileDocumentManagerImpl.contentsChanged`) | A file changed from outside, with and without unsaved edits in its document |
| FR-TC-01 | Rust toolchains: detect the installed ones and the default one, resolve the toolchain of the workspace, show its version and the source of its standard library | RustRover: detects the toolchain installed by rustup and shows the toolchain version and the standard library path ([Rust toolchain][rr-toolchain]); rustup: the override precedence, from the command-line shorthand down to the default toolchain ([overrides][rustup-overrides]) | The toolchain resolved for a fixture follows the rustup precedence for a directory (a directory override, then `rust-toolchain.toml`, then the default); a toolchain the workspace names (`rust-toolchain.toml`, including a `path` toolchain) never runs without trust; a missing toolchain is reported as missing and is never downloaded without a gesture of the person, although rustup installs it by default ([`RUSTUP_AUTO_INSTALL`][rustup-env]) |
| FR-CARGO-01 | The Cargo project model: the workspace members, their targets and dependencies, reloaded when a manifest changes | RustRover: the Cargo tool window shows the workspace members and targets, and the model reloads when `Cargo.toml` changes, in the IDE or outside it ([loading Cargo projects][rr-cargo-load]) | Loading without trust is refused; the members and targets come from `cargo metadata --format-version 1`, never from parsing `Cargo.toml`; a change of a manifest on disk reloads the model; fetching dependencies follows NFR-PRIV-01 (P13) |
| FR-BLD-01 | Build, run, test and check with Cargo, with output and diagnostics | RustRover: a run builds first ("the Build step is included") ([Cargo configuration][rr-run]); the default test configuration runs `cargo test --workspace` ([tests][rr-tests]); Cargo Check runs on the fly, and its findings go to the *Problems* tool window ([external linters][rr-linters]). IntelliJ: *Stop* is a soft kill (`SIGINT`) and *Kill Process* sends `SIGKILL` ([run tool window][ij-run]); each test shows its status and duration ([test runner][ij-tests]) | A run builds first; *Stop* and *Kill* end the process group as the reference does; each `compiler-message` of `--message-format=json` becomes a diagnostic at its position; each test of the workspace shows its status and duration (P12) |
| FR-TERM-01 | Terminal: open, write, resize, scroll, select, close | RustRover: the terminal "runs with your default system shell", in "the root directory of the current project" ([terminal][rr-terminal]) | The shell is the person's default shell, in the root of the workspace, with the person's environment; in a restricted workspace, opening it asks for trust, and a refusal starts no shell ([restricted mode](../architecture/processes-and-trust.md#the-restricted-mode)); an `exec` failure becomes a typed error |
| FR-ED-01 | Keep the document of each open file: apply the deltas of the UI in order, number the versions, propose the core's text changes on a base version, resynchronize the UI after a divergence | No reference IDE splits the text this way ([ADR-0002](../decisions/ADR-0002-the-core-owns-the-truth.md)): own behavior | Property test: after random deltas and proposals, the copy of the UI equals the document; a proposal on a stale base is refused |
| FR-ED-02 | Write the file of the editor with the guarded write, and recover the text after a crash from the draft | IntelliJ: the save triggers (focus loss, before build and run, closing the workspace, exit; `GeneralSettings`, `SaveAndSyncHandlerImpl`). VS Code: a backup of each modified document 1,000 ms after the last change, postponed while typing (`WorkingCopyBackupTracker`). Divergence: the draft adds the maximum delay that the backup lacks | A crash loses no keystroke beyond the limit (NFR-DUR-01); each save trigger writes every document with unsaved edits |
| FR-ED-03 | Highlight Rust with tree-sitter, incrementally, for a named version | Zed: Rust uses the grammar `tree-sitter/tree-sitter-rust` ([Rust in Zed][zed-rust]) | NFR-EDIT-01 at the reference sizes; complexity test (NFR-PERF-01) |
| FR-ED-04 | Place each file in its size tier (full, editing only, not opened), tell the person the limit and the size, and take the limits from the settings | The method of the JetBrains IDEs ([editing](../architecture/editing.md#size-limits)) | Files one byte below and above each limit; raising a limit in the settings changes the tier |
| FR-ED-05 | Check the content of each file on opening (NUL byte, valid UTF-8 with or without a BOM, one line ending, U+2028 and U+2029), open it read only with the reason, and offer the gesture that converts it where one exists | The sources of each case in [text and positions](../architecture/text-and-positions.md#file-content) | One file per case reaches its state with its notice; the gesture makes it editable; each invisible and bidirectional character is marked ([text and positions](../architecture/text-and-positions.md#invisible-and-bidirectional-characters)) |
| FR-LSP-01 | One rust-analyzer session per workspace root, created by the launcher, only with trust, with the toolchain of the workspace; each open document is synchronized in it | rust-analyzer: build scripts and procedural macros run by default, and the project's configuration can replace `rustc` with any program ([security][ra-security]); its VS Code extension declares `"untrustedWorkspaces": { "supported": false }` (`editors/code/package.json`, read on 2026-12-05); Zed's Restricted Mode keeps language servers from starting ([worktree trust][zed-trust]). IntelliJ: after an unexpected stop the server is shown as terminated and restarts only by hand (`LspClientManagerImpl.handleServerStop`, `RestartLspServerAction`) | No rust-analyzer process without trust; one process per root during the journey; no `didChange` carries the whole document; the diagnostics of check on save reach the document; a crash leaves the session terminated until a restart by hand |
| FR-SET-01 | Settings of the IDE and of the workspace | RustRover: settings of the project and global settings ([settings][rr-settings]); VS Code: "Workspace settings are specific to a project and override user settings" ([settings][vscode-settings]) | A workspace value takes precedence over the person's, except a setting of the person's scope, which a value in `.kinein/` never sets, with a notice ([persistence](../architecture/persistence.md#three-classes-plus-the-build-tree)); personal state never lives in the workspace tree (NFR-DATA-01) |

## N1: the daily Rust work

| ID | Capability | Acceptance |
| --- | --- | --- |
| FR-GIT-01 | Git: status, diff, log, blame, stage, commit, branches; off without trust (RustRover: in safe mode "VCS support is fully disabled") | The workspace's `core.fsmonitor` never runs without trust |
| FR-DBG-01 | Debugging over DAP: start, stop, steps, stack, variables, evaluation, memory, disassembly (Zed: CodeLLDB first and GDB second for Rust) | Defined with N1 |
| FR-FMT-01 | Format with rustfmt and the workspace's configuration, with trust | The result equals `rustfmt` run on the same file with the same configuration |
| FR-LINT-01 | Clippy as the check on save (RustRover: "You can choose between Cargo Check and Clippy") | The findings equal those of `cargo clippy` on the same workspace |
| FR-PRJ-01 | Create a Cargo package or workspace from a template | The result equals `cargo new` with the same options |
| FR-CA-01 | Configuration recipes with a preview and an apply step | Applying writes exactly the preview |
| FR-SETUP-01 | Installation guide for the tools: rustup, its components and rust-analyzer | No `--version` runs on the core's loop; each install is a job started by a gesture |
| FR-ED-06 | Highlighting for the other file types of the repository (P14) | Defined with N1 |

## C: the C work

The reference is CLion 2026.3, with VS Code CMake Tools and Qt Creator for CMake and kits.

| ID | Capability | Reference | Acceptance |
| --- | --- | --- | --- |
| FR-TC-02 | C toolchains: detect the installed ones, keep one as the default, apply the environment script of a toolchain | A toolchain groups CMake, the build tool, the compilers, the debugger and the environment; one is the default ([toolchains][clion-toolchains]) | Each detected tool is named; the environment of the script reaches configure, build and run; a compiler the workspace defines never runs without trust |
| FR-CMK-01 | CMake profiles, with the configure and build presets loaded read only; configure, reload, reset of the cache; the targets; `compile_commands.json` of the active profile | [CMake profiles][clion-profile] (the model through the CMake File API), [CMake presets][clion-presets], [reload][clion-reload] | Configuring without trust is refused; a configure preset becomes a read-only profile; the targets come from the reply of the CMake File API, not from parsing `CMakeLists.txt` |
| FR-BLD-02 | Build, run and test a CMake target, with output and diagnostics | Running builds first ([application][clion-runconfig]); CTest tests found on opening, with status and duration ([CTest][clion-ctest]); build errors in *Problems* ([problems][clion-problems]) | Running builds first; the CTest tests of the profile each show status and duration; a compiler error becomes a diagnostic at its position |
| FR-LSP-02 | One clangd session per root, with `compile_commands.json` and `--query-driver` only for a compiler detected without trust | The IntelliJ LSP client, as in FR-LSP-01 | One clangd per root; changing the profile changes the diagnostics; a crash leaves the session terminated until a restart by hand |
| FR-ED-07 | Highlight C with tree-sitter | As FR-ED-03 | As FR-ED-03 |
| FR-FMT-02 | Format with the workspace's `clang-format`, with trust | | The result equals `clang-format` with the same `.clang-format` |
| FR-CMK-02 | Assisted editing of CMake: targets, libraries, language standard, presets, sanitizers | | A preview before writing |
| FR-PRJ-02 | Create a C project from a template | | Defined with the level |

## C++: what C++ adds

| ID | Capability | Acceptance |
| --- | --- | --- |
| FR-ED-08 | Highlight C++ with tree-sitter | As FR-ED-03 |
| FR-CMK-03 | The C++ language standard of a CMake profile | Changing it changes `compile_commands.json` and the clangd diagnostics |
| FR-PRJ-03 | Create a C++ project from a template | Defined with the level |

## N2: the differentiator

The order and the design of N2 belong to the maintainer.

| ID | Capability |
| --- | --- |
| FR-EMB-01 | Flashing and probes |
| FR-EMB-02 | Serial |
| FR-EMB-03 | SDKs: ESP-IDF, Zephyr (`west`), PlatformIO |
| FR-EMB-04 | Memory and registers |
| FR-SEM-01 | The IDE's own semantic analysis: local index, definition, reference and scope |
| FR-SEM-02 | Quality and coverage |

[clion-processes]: https://www.jetbrains.com/help/clion/working-with-processes.html
[clion-open]: https://www.jetbrains.com/help/clion/opening-reopening-and-closing-projects.html
[rr-security]: https://www.jetbrains.com/help/rust/project-security.html
[rr-system]: https://www.jetbrains.com/help/rust/system-settings.html
[trash]: https://specifications.freedesktop.org/trash/latest/
[ij-find]: https://www.jetbrains.com/help/idea/finding-and-replacing-text-in-project.html
[rr-toolchain]: https://www.jetbrains.com/help/rust/rust-toolchain.html
[rustup-overrides]: https://rust-lang.github.io/rustup/overrides.html
[rustup-env]: https://rust-lang.github.io/rustup/environment-variables.html
[rr-cargo-load]: https://www.jetbrains.com/help/rust/loading-cargo-projects.html
[rr-run]: https://www.jetbrains.com/help/rust/cargo-run-debug-configuration.html
[rr-tests]: https://www.jetbrains.com/help/rust/performing-tests.html
[rr-linters]: https://www.jetbrains.com/help/rust/rust-external-linters.html
[ij-run]: https://www.jetbrains.com/help/idea/run-tool-window.html
[ij-tests]: https://www.jetbrains.com/help/idea/test-runner-tab.html
[rr-terminal]: https://www.jetbrains.com/help/rust/terminal-emulator.html
[zed-rust]: https://zed.dev/docs/languages/rust
[ra-security]: https://rust-analyzer.github.io/book/security.html
[zed-trust]: https://zed.dev/docs/worktree-trust
[rr-settings]: https://www.jetbrains.com/help/rust/configuring-project-and-ide-settings.html
[vscode-settings]: https://code.visualstudio.com/docs/configure/settings
[clion-toolchains]: https://www.jetbrains.com/help/clion/how-to-create-toolchain-in-clion.html
[clion-profile]: https://www.jetbrains.com/help/clion/cmake-profile.html
[clion-presets]: https://www.jetbrains.com/help/clion/cmake-presets.html
[clion-reload]: https://www.jetbrains.com/help/clion/reloading-project.html
[clion-runconfig]: https://www.jetbrains.com/help/clion/run-debug-configuration-application.html
[clion-ctest]: https://www.jetbrains.com/help/clion/ctest-support.html
[clion-problems]: https://www.jetbrains.com/help/clion/problems-tool-window.html
