# Failure modes

Owner: the failure modes the project rules out, how each one arises, the rule that prevents it and
where that rule is enforced. It owns the third condition before code
([constraints](../product/constraints.md#engineering-before-code)). The causes the core names at run
time are in [failures](../architecture/failures.md), and the threats in the
[threat model](../architecture/threat-model.md).

State on 2026-12-11: the list was approved by the maintainer on 2026-12-05. The code is the crate
[base](../crates/base.md); each rule is enforced by the mechanism its owner describes, and the owner
states whether that mechanism exists yet.

## The pattern

The failure modes below share one shape: **the rule existed as an intention, and nothing enforced
it where the effect happens.** Trust checked at some call sites, not where a process is born;
durability left to a timer of the interface; a deadline left to each handler; a gate that reads
text instead of structure. So each row ends in the mechanism that enforces the rule, not in advice.
A rule with no mechanism is a gap, and a review that finds one says so.

The modes are grouped by the part of the IDE they hit:

| Section | Modes |
| --- | --- |
| [Text and editing](#text-and-editing) | FM-01, FM-02, FM-03, FM-11 |
| [Durability and personal state](#durability-and-personal-state) | FM-04, FM-13 |
| [Trust and processes](#trust-and-processes) | FM-05, FM-06, FM-18 |
| [Execution](#execution) | FM-07, FM-08, FM-09, FM-10, FM-19 |
| [Boundaries and structure](#boundaries-and-structure) | FM-12, FM-14, FM-21, FM-22, FM-23 |
| [Verification and ceremony](#verification-and-ceremony) | FM-15, FM-16, FM-17, FM-20 |

## Text and editing

| ID | Failure mode | How it arises | Rule | Enforced by |
| --- | --- | --- | --- | --- |
| FM-01 | The interface owns the text | The editing component holds the only copy, so the language server, the highlighter and the save are each fed the whole file, at every keystroke | The core owns the text; after the opening, no message carries the whole document ([ADR-0002](../decisions/ADR-0002-the-core-owns-the-truth.md)) | NFR-EDIT-01; [editing](../architecture/editing.md#who-owns-what) |
| FM-02 | The cost of opening grows faster than the file | A step per line or per token walks again over what was already read, and only one size is ever tried | Every path that depends on the size of its input has a complexity test at the four reference sizes | NFR-PERF-01; [test strategy](../engineering/test-strategy.md#complexity) |
| FM-03 | The cost of an edit depends on the size of the file | An edit event copies, converts or reads the whole document: the component hands over the whole text, or a position is counted from the start of the file | The work of an edit event is proportional to the change | NFR-EDIT-01; the criteria of the [component](../architecture/editing.md#the-component) and of P05 |
| FM-11 | Analysis work proportional to the file, not to the change | The parser is created again for each analysis, or highlighting walks the whole tree from the root | State kept between calls; work proportional to the change, in highlighting and in every algorithm of the core | NFR-PERF-01; FR-ED-03 |

## Durability and personal state

| ID | Failure mode | How it arises | Rule | Enforced by |
| --- | --- | --- | --- | --- |
| FM-04 | Durability as a timer of the interface, with no maximum delay | A debounce restarts at each key, so continuous typing writes nothing, and the timer dies with the process that runs it | The core writes the draft, with a maximum delay | NFR-DUR-01; [persistence](../architecture/persistence.md#durability-of-typed-text) |
| FM-13 | Personal state in the workspace tree | Drafts and session state written under the workspace end up in version control or in the hands of other people | Personal state and cache live in the XDG directories, outside the workspace tree | NFR-DATA-01; [persistence](../architecture/persistence.md#three-classes-plus-the-build-tree) |

## Trust and processes

| ID | Failure mode | How it arises | Rule | Enforced by |
| --- | --- | --- | --- | --- |
| FM-05 | An untrusted workspace runs its own code | Trust is checked at some call sites, not where a process is born; and a file of the workspace can name a program: a toolchain file, a build script, a setting of a language server | Trust is decided in the launcher, where every process is born, including for an argument that names a program | NFR-SEC-01; [hostile project](../architecture/processes-and-trust.md#the-hostile-project) |
| FM-06 | Processes created in many places | Each module calls the process API itself, so no single policy of trust, environment, deadline and process group applies | Only `sys-process` creates a process, and only `launch` uses it | Clippy and the check of the crate graph ([building blocks](../architecture/building-blocks.md#what-enforces-each-rule)) |
| FM-18 | A failed `exec` aborts | Code that runs in the child after the fork, such as the setup of a terminal session, meets a failed `exec` by aborting, and the person gets a core dump instead of an error | The launcher returns an `exec` failure as a typed error | A launcher test ([processes and trust](../architecture/processes-and-trust.md#the-launcher)) |

## Execution

| ID | Failure mode | How it arises | Rule | Enforced by |
| --- | --- | --- | --- | --- |
| FM-07 | No record of duration, process or queue | Records are added handler by handler, so none covers every request, and a slow path cannot be found | One structured record per request, per process and per job, opened at a single entry point | NFR-OBS-01 |
| FM-08 | The loop blocked by an external call | A call to a tool, to the disk or to a server runs on the loop, so a ping and a cancellation wait behind it | The loop never blocks; every external call runs outside it, with a deadline and cancellation | E1 and NFR-EXE-01 ([execution](../architecture/execution.md#invariants)) |
| FM-09 | A request with no id, deadline or cancellation | Each handler chooses its own deadline, or none, and a response cannot be matched with its request | Every request has an id, a deadline and cancellation; the type of a work request requires a deadline | E2 and NFR-EXE-02 |
| FM-10 | A stale result applied over a newer one | A result arrives after a newer request on the same resource, and nothing compares their generations | Generations per workspace and per document; the result of an old generation is never applied | E6, with an ordering test |
| FM-19 | A failure with no cause of its own | An expired deadline reported as "stale" tells the person to repeat a request that will fail the same way | Each failure has its own named cause: `DeadlineExceeded`, `RequestCancelled` | E7; [failures](../architecture/failures.md#rules-of-every-failure) |

## Boundaries and structure

| ID | Failure mode | How it arises | Rule | Enforced by |
| --- | --- | --- | --- | --- |
| FM-12 | A contract with no single source | A schema written once and never read again drifts from the code of both sides, and nothing fails | One source of the shapes; both sides are checked against it, and a change on one side only fails the build or a test | NFR-CON-01; [contract](../architecture/contract.md#the-contract) |
| FM-14 | Domain logic in the interface | Views reach the transport directly, and a facade in the interface grows with every feature, so a rule lives in two places | The frontend shows what the core asserts and sends intent; the command-line client test ([ADR-0002](../decisions/ADR-0002-the-core-owns-the-truth.md)) | [Context](../architecture/context.md#what-each-component-decides) and review |
| FM-21 | Infrastructure in the domain | The framing of a protocol or an event channel lives in a domain module, and the other modules come to depend on it | One responsibility per crate; a dependency only goes to a lower rank | The check of the crate graph ([building blocks](../architecture/building-blocks.md#the-mechanism)) |
| FM-22 | One object with the state of every module | A central object gains a field with each feature, and its methods spread over many files | A composition root, `app`, creates the objects of the crates and injects the ports; no object holds the state of every module | Review and the gate of file roles ([file roles](../architecture/file-roles.md#what-enforces-each-rule)) |
| FM-23 | Routing by a chain of conditions | Each new method adds a branch to one dispatch function, which every change then touches | A method table in `protocol` | Review |

## Verification and ceremony

| ID | Failure mode | How it arises | Rule | Enforced by |
| --- | --- | --- | --- | --- |
| FM-15 | A gate built on a text heuristic | A gate that reads source text instead of structure misses most planted defects and rejects correct forms | Only deterministic gates enter, each with its effectiveness measured on a versioned corpus | [Gates](../engineering/gates.md) |
| FM-16 | A test that synchronizes on time | A sleep or a fixed timeout passes on an idle machine and fails under the load of the suite itself, with no defect | No test synchronizes on a fixed time; a deadline is a parameter of the test; flakiness is measured in batches | E10; [test strategy](../engineering/test-strategy.md) |
| FM-17 | A gate that checks an artifact other than the one built | The gate finds an older binary in the tree and passes on it | A check reads the artifact of its own run | [Gates](../engineering/gates.md) |
| FM-20 | Ceremony growing faster than the product | Documents, gates and scripts nobody asked for multiply, and repeat what a tool already enforces | A new document, gate or script only at the maintainer's request; one fact, one owner; a rule a tool enforces is not repeated in text | [Rules of this tree](../README.md#rules-of-this-tree) |
