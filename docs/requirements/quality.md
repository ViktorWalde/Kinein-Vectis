# Quality requirements

Owner: the measured limit of each quality of the IDE, the method that measures it and what
enforces it. A requirement with nothing that enforces it does not count as met.

State on 2026-12-05: no requirement is met. A requirement that cites a decision of the maintainer
was accepted on that date; one marked **proposal** waits for the pending decision it cites
([pending decisions](../risks/pending-decisions.md)); every other was accepted by the maintainer on
2026-11-14.

## Measurement reference

- Machine: the [machine of reference](../product/constraints.md#the-machine-of-reference).
- Sizes: Rust files of **85, 2,500, 20,000 and 40,000 lines**; the fixtures still have to be
  generated ([test strategy](../engineering/test-strategy.md#performance)).
- Every measurement states its date, binary, profile and method.

## Execution and contract

| ID | Requirement | Limit | Method | Enforced by |
| --- | --- | --- | --- | --- |
| NFR-EXE-01 | The core's loop does only state work; processes, the workspace's disk and the network never run on it | State request: p99 ≤ 10 ms, maximum ≤ 50 ms | Per-request record | A guard that fails I/O on the loop in the tests and in the debug build |
| NFR-EXE-02 | Every request has a deadline and can be cancelled | The ping and the cancellation answer in ≤ 50 ms while a tool is hung | Ping and cancel while a fake tool is hung | Test with a fake tool hung on a lock, with no sleep |
| NFR-CON-01 | The contract has a single source | Changing a method or a field on one side only fails the build or a test | Mutant of the contract | Contract test ([contract](../architecture/contract.md)) |
| NFR-OBS-01 | Every request, process and job leaves a structured record, with no secret | 100% of requests recorded; zero secrets | Test with an in-memory collector; redaction test | The single entry point of a request |

## Editing and performance

| ID | Requirement | Limit | Method | Enforced by |
| --- | --- | --- | --- | --- |
| NFR-EDIT-01 | Editing does not cost the whole file | Per 1-character editing event in the 20,000-line file: the core's work p95 ≤ 16 ms; no message after the opening carries the whole document | Record; message sizes | Test at the reference sizes |
| NFR-EDIT-02 | The editor is as fast and as light as its component alone | At the four reference sizes: key to frame p95 ≤ 1.25 times and worst case ≤ 2 times the component alone, opening ≤ 1.25 times, RSS ≤ 1.5 times; input methods and the accessibility tree at least as in the component alone (the maintainer's decision of 2026-11-25). The component is P06 | The method of the [test strategy](../engineering/test-strategy.md#performance), with the component alone measured on the machine of reference | Performance test with a verdict; input method and accessibility tests ([editing](../architecture/editing.md#acceptance)) |
| NFR-EDIT-03 | A file beyond a size limit degrades in a declared way, never in silence and never by freezing the UI | Full tier up to the code insight limit; editing only up to the opening limit; not opened above it; the values come from the measurement (the maintainer's decisions of 2026-11-23 and 2026-11-25) | Files one byte below and above each limit | Tier test ([editing](../architecture/editing.md#size-limits)) |
| NFR-PERF-01 | No path of the core grows faster than linearly with the size of the file or the workspace | From 20,000 to 40,000 lines, the time grows at most 2.5 times (**proposal**, P02) | Complexity test at the four sizes | Complexity test per path ([test strategy](../engineering/test-strategy.md#complexity)) |
| NFR-MEM-01 | Memory budget of the core while editing | Core RSS ≤ 60 MB after opening, indexing and editing the 20,000-line file | `/proc/<pid>/status` | Performance test with a verdict |

## Security and privacy

| ID | Requirement | Limit | Method | Enforced by |
| --- | --- | --- | --- | --- |
| NFR-SEC-01 | Without trust, nothing the workspace defines runs | Zero marks in the hostile project for the opening of the workspace, for each automatic request of the UI and for the first file of each language | Each path by which a workspace can run its own code, as a fixture ([hostile project](../architecture/processes-and-trust.md#the-hostile-project)) | The launcher and the hostile project test, with a mutant of the guard |
| NFR-SEC-02 | Every process states where it came from | Every launch recorded with program, origin and trust decision | Launcher record | The origin is a mandatory field of the launch request |
| NFR-SEC-03 | The core accepts no connection | Zero listening sockets of the core process, from its start to its shutdown (the maintainer's decision of 2026-11-26) | The sockets of the core listed from `/proc` after the opening of a workspace | Test with a mutant that opens a listening socket ([threat model](../architecture/threat-model.md#the-frontend-and-the-core)) |
| NFR-PRIV-01 | Zero telemetry; nothing leaves the machine without a gesture of the person | Zero network connections started by the core without an explicit request | Test with the network denied | The same test |

## Data and durability

| ID | Requirement | Limit | Method | Enforced by |
| --- | --- | --- | --- | --- |
| NFR-DUR-01 | Typed text survives the crash of any process | At most **2 s** of continuous typing lost, whatever the length of the typing (the maintainer's decision of 2026-11-22) | `kill -9` on the UI and on the core after long typing with no pause | Crash test with a mutant that removes the maximum delay |
| NFR-DUR-02 | Writing a workspace file is atomic | No crash leaves a workspace file truncated or mixed (the maintainer's decision of 2026-11-26) | Crash injected between the write and the rename | Crash test on writing |
| NFR-DUR-03 | Opening and saving a file with no edit writes the same bytes | Zero bytes changed: the line ending, the BOM and every character are kept (the maintainer's decision of 2026-11-24) | Files with LF, CRLF, a BOM, U+00A0, a character outside the BMP, a combining mark, tabs and no final line break | Round-trip test ([text and positions](../architecture/text-and-positions.md#acceptance)) |
| NFR-DUR-04 | Losing the protection of typed text is never silent | While a draft cannot be written, a notice with the cause stays on screen, and it clears at the first write that succeeds (the maintainer's decision of 2026-11-26) | A fake file system that fails each write of a draft; a full tmpfs | Test with a mutant that only writes the failure to the log ([failures](../architecture/failures.md#the-file-system)) |
| NFR-DUR-05 | One core writes the state of a workspace | A second opening of an open workspace is refused with `WorkspaceInUse`; after a `kill -9` of the first core, with a child process of it still running, the next opening succeeds (the maintainer's decision of 2026-11-26) | Two cores on one workspace | Test with mutants without the lock and without close-on-exec ([failures](../architecture/failures.md#the-file-system)) |
| NFR-DATA-01 | Personal state and cache do not live in the workspace tree | Zero per-person files under `.kinein`; opening without trust writes nothing in the workspace | Listing of the tree before and after | Opening test ([persistence](../architecture/persistence.md)) |

## Engineering quality

Zero tolerance holds from the start: no warning, no known defect and no technical debt is
tolerated, and a test whose result varies between runs is a defect (the maintainer's decision of
2026-11-26).

| ID | Requirement | Limit | Enforced by |
| --- | --- | --- | --- |
| NFR-QUA-01 | Code with no warning | Zero `rustc` warnings in every build of the workspace, the tests included | The lint levels of the workspace and the CI ([code standard](../engineering/code-standard.md)) |
| NFR-QUA-02 | Clean static analysis | Zero Clippy findings with the lint groups of the workspace | The CI ([static analysis](../engineering/static-analysis-and-supply-chain.md)) |
| NFR-QUA-03 | Tests green | The whole suite passes in the debug and release profiles; the checks that need a nightly toolchain run in a job of their own ([static analysis](../engineering/static-analysis-and-supply-chain.md#the-checks-that-need-a-nightly-toolchain); the maintainer's decision of 2026-12-10, P09) | The CI ([gates](../engineering/gates.md)) |
| NFR-QUA-04 | The product builds with the stable toolchain pinned in the repository | No `#![feature]` and no `-Z` option in a build of the product (the maintainer's decision of 2026-12-10, P09) | The pinned toolchain ([toolchain and build](../engineering/toolchain-and-build.md)) |
| NFR-QUA-05 | No `unsafe` in the project's own crates | A crate that needs `unsafe` is named by an ADR, and each block states the invariant it relies on (**proposal**, P08) | The lint levels of the workspace ([code standard](../engineering/code-standard.md)) |
| NFR-ARCH-01 | The core does not depend on the frontend | No crate of the core has Slint or a crate of the frontend in its dependency graph | A check of the crate graph from `cargo metadata` ([building blocks](../architecture/building-blocks.md)) |
| NFR-PORT-01 | The platforms of the IDE | Linux x86_64; another platform enters by a decision of its own, with a CI job of its own (the maintainer's decision of 2026-11-26) | The suite on each platform, in the CI |
