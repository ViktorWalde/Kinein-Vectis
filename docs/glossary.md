# Glossary

Owner: what each term of the domain means, and which name the code gives it. The rules of each
term stay in its owner, linked in the last column; the other files use these terms and do not
define them again.

One concept has one name in this tree and in the code. A word with more than one meaning is always
written with its qualifier ([Words with more than one meaning](#words-with-more-than-one-meaning)).
The method is the ubiquitous language of Evans (*Domain-Driven Design*, 2003, chapter 2). Where a
reference IDE or the Rust tools name a concept, the term is their name.

```mermaid
classDiagram
    direction LR
    class Workspace {
        root
        trust
        settings
    }
    class Document {
        version of record
        size tier
    }
    Workspace --> Document : holds open
    Workspace --> LspSession : one per root
    Workspace --> CargoWorkspace : may hold
    Workspace --> RustToolchain : resolves
    CargoWorkspace --> Package : members
    Package --> CargoTarget : defines
    Document --> Version : numbered by the core
    Document --> Draft : unsaved edits
    LspSession --> Document : synchronizes
    Delta --> Version : base version
    Proposal --> Version : base version
```

## Workspace and trust

| Term | Meaning | Name in the code | Owner |
| --- | --- | --- | --- |
| workspace | The folder the person opens in the IDE; RustRover and CLion call it a project. Trust, settings, personal state, cache and the LSP session belong to it | `WorkspaceUntrusted` | [functional requirements](requirements/functional.md) (FR-WS-01) |
| root | The canonical path of the workspace folder; the identifier of the workspace derives from it | | [persistence](architecture/persistence.md) |
| trust | The person's grant that lets a workspace run what it defines: Cargo and its build scripts, procedural macros, the toolchain it names, rust-analyzer, its git configuration | | [processes and trust](architecture/processes-and-trust.md) |
| trusted folder | A folder that makes every workspace opened inside it trusted: the Trusted Locations of RustRover 2026.3 ([project security](https://www.jetbrains.com/help/rust/project-security.html)) | | [processes and trust](architecture/processes-and-trust.md) |
| restricted mode | A workspace without trust: reading, navigating, editing, searching and highlighting work, and nothing the workspace defines runs. RustRover 2026.3 calls it safe mode; VS Code and Zed, Restricted Mode | | [processes and trust](architecture/processes-and-trust.md#the-restricted-mode) |
| origin | Where a program comes from: detected by the IDE, defined by the workspace, or a tool configured by the workspace. Trust is decided by it | | [processes and trust](architecture/processes-and-trust.md) |
| settings | Values that change what the IDE does, of the person or of the workspace. Those of the workspace live in `<root>/.kinein/` and travel through git. Each setting has a scope, the person's or the workspace's | | [persistence](architecture/persistence.md) |
| personal state | What belongs to one person in one workspace: session, drafts and local choices. It never lives in the workspace tree | | [persistence](architecture/persistence.md) |
| cache | Derived data of a workspace that can be created again, outside its tree | | [persistence](architecture/persistence.md) |

## Rust projects

| Term | Meaning | Owner |
| --- | --- | --- |
| Cargo workspace | "A collection of one or more packages, called workspace members, that are managed together" ([Cargo, Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)) | [functional requirements](requirements/functional.md) (FR-CARGO-01) |
| package | A `Cargo.toml` with a `[package]` section, and its targets | FR-CARGO-01 |
| Cargo target | What a package builds: "Packages can have library, binary, example, test, and benchmark targets" ([Cargo, Targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html)) | FR-CARGO-01, FR-BLD-01 |
| Cargo project model | The members of a Cargo workspace, their targets and their dependencies, as `cargo metadata --format-version 1` reports them | FR-CARGO-01 |
| Rust toolchain | "A single installation of the Rust compiler", named `<channel>[-<date>][-<host>]` ([rustup, Toolchains](https://rust-lang.github.io/rustup/concepts/toolchains.html)) | FR-TC-01 |
| toolchain override | What selects the Rust toolchain of a directory instead of the default, in the order of rustup: the command-line shorthand, `RUSTUP_TOOLCHAIN`, a directory override, `rust-toolchain.toml` ([rustup, Overrides](https://rust-lang.github.io/rustup/overrides.html)) | FR-TC-01 |

## C and C++ projects

| Term | Meaning | Owner |
| --- | --- | --- |
| CMake project | The CMake project under the root of a workspace. CMake is its truth | FR-CMK-01 |
| CMake target | A target of the CMake project, which the person builds, runs and tests | FR-BLD-02 |
| C toolchain | CMake, the build tool, the C and C++ compilers, the debugger and their environment, which a script can set up; independent of the workspace, and one is the default (CLion 2026.3, [Toolchains](https://www.jetbrains.com/help/clion/how-to-create-toolchain-in-clion.html)). VS Code CMake Tools and Qt Creator call a similar set a kit | FR-TC-02 |
| CMake profile | How a workspace builds its CMake project: the C toolchain, the build type, the generator, the CMake options, the build options, the environment and the build directory. A CMake preset becomes a read-only profile (CLion 2026.3, [CMake profiles](https://www.jetbrains.com/help/clion/cmake-profile.html)) | FR-CMK-01 |

## Documents and editing

| Term | Meaning | Owner |
| --- | --- | --- |
| file | The bytes on disk. Opening and saving with no edit writes the same bytes (NFR-DUR-03) | [text and positions](architecture/text-and-positions.md#file-content) |
| document | The core's text of an open file: UTF-8, lines split on `\n`, with its version, size tier and draft. The UI holds a copy and never decides it | [editing](architecture/editing.md) |
| version | The number of one state of the text of a document. The core numbers it; each accepted delta makes a new one, and the same number reaches the UI, the LSP session and every result computed for it. It is the generation of the document | [editing](architecture/editing.md) |
| version of record | The current version of a document in the core: the truth for the file, the draft and the LSP session | [editing](architecture/editing.md) |
| base version | The version a delta or a proposal was computed on | [editing](architecture/editing.md) |
| delta | One edit of the UI: the base version, the start (line and byte column), the number of bytes removed and the inserted text. The core resolves the end on the text of the base version | [text and positions](architecture/text-and-positions.md#between-the-ui-and-the-core) |
| acknowledgment | The core's answer to a delta, with the version it produced. Its whole shape belongs to the editing protocol (P05) | [editing](architecture/editing.md) |
| proposal | A text change of the core (format, rename, fix) sent to the UI on a base version. The UI applies it only on that version, and it comes back as a delta | [editing](architecture/editing.md) |
| divergence | A copy in the UI that differs from the document. The text and the version of the core replace the copy | [editing](architecture/editing.md) |
| resynchronization | The message that carries a whole document after a divergence, recorded as a defect: no other message after the opening carries the whole document (NFR-EDIT-01) | [editing](architecture/editing.md) |
| draft | The core's copy of the edits not yet in the file, written within a maximum delay of each accepted delta (NFR-DUR-01) | [persistence](architecture/persistence.md#durability-of-typed-text) |
| save trigger | An event that writes every document with unsaved edits: the window loses focus, before a build, run, test, check or configure, closing the workspace, exit, and the person's save | [editing](architecture/editing.md#the-life-of-a-document) |
| conflict | The state of a document whose file changed on disk while it had unsaved edits: the person keeps the disk or the memory version, seeing their diff | [editing](architecture/editing.md#the-life-of-a-document) |
| size tier | Where a file falls by its size on disk: full; editing only, with no highlighting and no LSP; or not opened. The core decides it from the limits in the settings | [editing](architecture/editing.md#size-limits) |
| code insight limit | The size above which a file leaves the full tier for editing only | [editing](architecture/editing.md#size-limits) |
| opening limit | The size above which a file is not opened in the editor | [editing](architecture/editing.md#size-limits) |
| read only | A document shown with no highlighting, no LSP and no edit reaching the file, because its content is not valid UTF-8, does not use a single line ending (LF or CRLF), or holds U+2028 or U+2029 | [text and positions](architecture/text-and-positions.md#file-content) |
| binary | A file with a NUL byte; it is not opened in the editor | [text and positions](architecture/text-and-positions.md#file-content) |

## Text and positions

Every position carries its unit in its type; only the conversions at a boundary change the unit.

| Term | Meaning | Name in the code | Owner |
| --- | --- | --- | --- |
| line | A line of a document, from 0, ended by `\n` | `LineIndex` | [text and positions](architecture/text-and-positions.md#inside-the-core) |
| byte offset | A position in UTF-8 bytes from the start of a document: the unit inside the core | `ByteOffset` | [text and positions](architecture/text-and-positions.md#inside-the-core) |
| byte column | A column in UTF-8 bytes from the start of a line, from 0: the unit between the UI and the core | `ByteColumn` | [text and positions](architecture/text-and-positions.md#between-the-ui-and-the-core) |
| UTF-16 column | A column in UTF-16 code units, from 0, as the LSP "Character offset on a line in a document (zero-based)" ([LSP 3.17](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/), "Position"): the unit of a language server that negotiates only `utf-16`, and of a debug adapter, which counts from the origin its client states | `Utf16Column` | [text and positions](architecture/text-and-positions.md#between-the-core-and-the-tools) |
| scalar column | A column in Unicode scalar values, from 1, as `rustc` reports it in its JSON diagnostics ([rustc, JSON output](https://doc.rust-lang.org/rustc/json.html)) | `ScalarColumn` | [text and positions](architecture/text-and-positions.md#between-the-core-and-the-tools) |
| display column | A screen column as GCC reports it, from the C level: a tab reaches the next multiple of `-ftabstop`, and a wide character counts 2 | `DisplayColumn` | [text and positions](architecture/text-and-positions.md#between-the-core-and-the-tools) |
| line ending | LF or CRLF. The core keeps only `\n` and writes back the line ending of the file | | [text and positions](architecture/text-and-positions.md#line-endings) |

## Requests and execution

| Term | Meaning | Name in the code | Owner |
| --- | --- | --- | --- |
| intent | What the UI sends for a gesture of the person; the core decides what follows | | [context](architecture/context.md) |
| fact | What the core asserts and the UI shows: state, the result of a rule, an effective path, trust | | [context](architecture/context.md) |
| request | A message of the contract that expects a response, identified by its id | `RequestId` | [contract](architecture/contract.md) |
| job | A long operation that runs outside the loop, with progress, a deadline and cancellation | `JobId` | [execution](architecture/execution.md#the-life-of-a-job) |
| deadline | The time limit that every external call and every work item carries. Its expiry ends the work with its own cause | `Deadline`, `DeadlineExceeded` | [execution](architecture/execution.md) |
| cancellation | The end of a request or a work item before its result, with its own cause | `RequestCancelled` | [execution](architecture/execution.md) |
| interruption | The end of a request or a work item before its result, by an expired deadline or a cancellation, each its own cause | `Interruption` | [execution](architecture/execution.md#invariants) |
| generation | The counter of a context that tells whether a result is stale: a result of an older generation is never applied. For a document, the generation is its version | `Generation` | [execution](architecture/execution.md) |

## Processes and tools

| Term | Meaning | Owner |
| --- | --- | --- |
| launcher | The only path that creates a process in the core. It decides by origin and trust, and sets the program, arguments, directory, environment, deadline, output cap and process group | [processes and trust](architecture/processes-and-trust.md) |
| tool | An external program the core runs through the launcher: `cargo`, `rustc`, rust-analyzer, rustfmt, Clippy, git; from the C level, the compilers, CMake and clangd | [processes and trust](architecture/processes-and-trust.md) |
| environment | The variables an external process receives, from an allow list; never the whole inherited environment | [processes and trust](architecture/processes-and-trust.md) |
| LSP session | One language server per workspace root, started by the launcher: rust-analyzer for Rust, clangd for C and C++. Each open document is synchronized in it by incremental `didChange` | [external processes](architecture/external-processes.md#the-lsp-session) (FR-LSP-01) |
| crash | An end of a process that no shutdown asked for, or a start that fails | [contract](architecture/contract.md#the-core-process) |
| diagnostic | A problem at a position, reported by a compiler or by a language server, with its column converted to the unit of the UI | [text and positions](architecture/text-and-positions.md#between-the-core-and-the-tools) |
| tool setup | Installing and configuring tools and SDKs, in N1 and N2 | FR-SETUP-01 |
| configuration recipe | A change to the files of a workspace, shown as a preview before it is applied | FR-CA-01 |

## Versions of other things

| Term | Meaning | Owner |
| --- | --- | --- |
| product version | The version of Kinein Vectis | None yet: no release exists ([threat model](architecture/threat-model.md#accepted-risks)) |
| protocol version | The version of the contract between the UI and the core (P04) | [contract](architecture/contract.md) |
| schema version | The version of the format of a file the core owns | [persistence](architecture/persistence.md) |

## Words with more than one meaning

| Word | Written as | Never alone for |
| --- | --- | --- |
| workspace | workspace: the folder the person opens; Cargo workspace | a Cargo workspace |
| target | Cargo target, CMake target, target tuple (of `rustc`), destination (of an atomic write) | any of them |
| toolchain | Rust toolchain; C toolchain | either one |
| profile | Cargo profile (`dev`, `release`: how Cargo builds); CMake profile (how a workspace builds its CMake project) | either one |
| project | CMake project | the folder the person opens, which is the workspace |
| package | package: a Cargo package | a package of the operating system |
| column | byte column, UTF-16 column, scalar column, display column | any of them |
| environment | environment: the variables of a process | tool setup |
| version | version: of a document | the product, protocol and schema versions |
| settings | settings: of the person or of the workspace | a configuration recipe, the Cargo configuration (`.cargo/config.toml`) or the CMake configure step |
