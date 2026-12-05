# Vision and scope

Owner: what Kinein Vectis is, for whom, its quality goals, the principles every decision follows,
the reference IDEs and the scope. The capabilities and their levels are in the
[functional requirements](../requirements/functional.md); the measured limits are in the
[quality requirements](../requirements/quality.md).

## The product

Kinein Vectis is a Linux-first IDE for embedded, systems and IoT development. It is a desktop
application in two parts:

- **the core**, a process that reads the workspace, runs the tools and keeps every fact of the IDE
  and the text of every open document;
- **the frontend**, which shows what the core asserts and sends the intent of the person.

Both are written in Rust, and the frontend uses Slint
([ADR-0001](../decisions/ADR-0001-rust-and-slint.md)). The IDE is developed in itself: it supports
Rust first, the language it is written in, then C, then C++. What sets it apart comes after those
three: tool setup, embedded work and a semantic analysis of its own.

```mermaid
flowchart LR
    PERSON["The person"] -->|gestures| FRONT["Frontend<br/>Rust + Slint"]
    FRONT -->|intents| CORE["Core<br/>Rust"]
    CORE -->|facts| FRONT
    CORE -->|launcher| TOOLS["Tools<br/>cargo, rustc, rust-analyzer, git;<br/>later compilers, CMake, clangd, probes"]
```

## Who it serves

| Stakeholder | What they expect |
| --- | --- |
| The person who uses the IDE | Rust, C and C++ work on Linux, embedded and systems work included: an editor that keeps up at any file size, loses no typed text, runs nothing they did not trust and behaves like the mature IDEs they know |
| A contributor | The architecture and the rules written down, a reproducible build, gates that explain a rejection, and review |
| The maintainer | Writes the algorithms, the concurrency, the protocol and the logic of the core; decides scope, architecture and every change of a rule |

## Quality goals

In priority order. Each goal is held by the requirements it names.

1. **Security.** Without trust, nothing the workspace defines runs (NFR-SEC-01 to NFR-SEC-03).
2. **Durability.** Typed text survives the crash of any process, and a write never leaves a file
   half written (NFR-DUR-01 to NFR-DUR-05).
3. **Responsiveness at any size.** An edit costs the change, not the file, and no path grows faster
   than the input (NFR-EDIT-01, NFR-PERF-01).
4. **Behavior of a mature IDE.** Each capability behaves like its reference IDE, or the requirement
   states the divergence and its reason ([functional requirements](../requirements/functional.md)).
5. **No silent defect.** What the compiler does not reject, a gate or a test rejects (NFR-QUA-01 to
   NFR-QUA-05; [silent defects](../engineering/silent-defects.md)).

## Principles

- **The core owns the truth; the frontend is thin.** Facts, rules, state, versions, effective
  paths, trust and persistence belong to the core. The frontend shows what the core asserts and
  sends the person's intent. The test: if a command-line client would need the same logic, the
  logic belongs to the core ([ADR-0002](../decisions/ADR-0002-the-core-owns-the-truth.md)).
- **The behavior comes from the reference IDEs**, each cited with the IDE, its version and the
  source. A known defect of a reference is not copied: the requirement states the divergence.
  Where no reference has the behavior, the test proves the expected behavior and how each failure
  is handled.
- **A ready component and a known tactic come first.** The project builds only what no component
  provides, with the reason written. The tactics of an IDE (large files, buffers, highlighting,
  index, language server) come from solid open-source IDEs, cited with version and source; their
  code is not copied. What Kinein builds is the orchestration and the embedded specialization:
  environment, toolchains and algorithms.
- **Zero telemetry.** Nothing leaves the machine without a gesture of the person (NFR-PRIV-01).
- **Engineering before code**, and **a product, not a prototype**: no deadline, and quality before
  dates ([constraints](constraints.md#engineering-before-code)).

## The reference IDEs

| Scope | Reference | Read for |
| --- | --- | --- |
| Rust: toolchain, Cargo, running, testing, safe mode | RustRover 2026.3, its help | Behavior |
| Behavior of the IntelliJ platform: trust, search, file sync, saving, settings, the run and test windows, the LSP client | IntelliJ IDEA 2026.3, its help and its source (`JetBrains/intellij-community`, branch `263`); the help of CLion 2026.3 where those have no page | Behavior and its technical reading. JetBrains is the reference for safe behavior |
| The Rust language server | rust-analyzer (release `2026-11-30`), its VS Code extension and Zed, whose sources are open | Behavior and its technical reading |
| C and C++: toolchains, CMake, kits | CLion 2026.3, with VS Code CMake Tools and Qt Creator; each version is checked again when its level is planned | Behavior |
| The rest of the behavior of an editor | VS Code and Zed | Behavior and its technical reading |

Each comparison reads only the passage of the case, in the code or in the official documentation.
The method of acceptance is in the
[test strategy](../engineering/test-strategy.md#acceptance-against-the-reference-ide).

## Scope

- **Languages, in order:** Rust, C, C++. The levels and their entry criteria are in the
  [functional requirements](../requirements/functional.md#levels). Another language enters by a
  decision of the maintainer.
- **Platform:** Linux x86_64 ([constraints](constraints.md#technical-constraints)).
- **Outside the product:** databases, Grafana, remote work over SSH, containers and notebooks.
