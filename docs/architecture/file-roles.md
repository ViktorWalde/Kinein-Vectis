# File roles

Owner: the role of each file inside a crate, what it declares about itself, its criticality, the
diagrams of each responsibility, how review judges one responsibility, and what enforces each
rule. Which crates exist, who may use whom and where an extension lives are in
[building blocks](building-blocks.md); the form of the header is in
[code standard](../engineering/code-standard.md#comments).

State: the three roles were approved by the maintainer on 2026-11-23; the declaration, the
criticality, the diagram of each responsibility and the review criteria by the maintainer's
decision of 2026-12-11. `base` is the one crate ([base](../crates/base.md)), and the gate of file
roles is not written: it enters with the second crate of the core
([what enforces each rule](#what-enforces-each-rule)).

## The problem, before the solution

A god file gathers responsibilities that have no reason to live together: the file grows because
it was the closest one, not because its parts belong to one subject. Its length does not find it:
a file of 150 lines can mix three subjects, and a specialist of 900 lines can hold one. The Linux
kernel has no rule on the length of a file (`kernel/sched/core.c` has 11,428 lines) and limits only
a function, by complexity: "The maximum length of a function is inversely proportional to the
complexity and indentation level of that function" ([coding style][kernel-style]; measured on
2026-12-11 on its `master`). A file is divided by its responsibilities, never by its length:
each one is declared, drawn and checked against the code.

## The three roles

A crate divides, file by file, into three roles. The rule is the one between crates: a file uses
only files below it, so the dependencies go down and there is no cycle. This is the *uses
hierarchy* (Parnas, "Designing Software for Ease of Extension and Contraction", *IEEE Transactions
on Software Engineering* SE-5(2), 1979), applied to the files of one crate.

```mermaid
flowchart TD
    O["orchestrator<br/>conducts the context of the crate<br/>with finished pieces, no specialized work"]
    O --> CA["coordinator<br/>the same, for one subcontext"]
    O --> S3["specialist<br/>one responsibility"]
    CA --> S1["specialist"]
    CA --> S2["specialist"]
    S1 --> S2
```

- **A specialist holds one responsibility and is closed:** it changes only when that
  responsibility changes. A new behavior enters as an extension
  ([building blocks](building-blocks.md#extensions)), never as a new part of the specialist: the
  open-closed principle (Meyer, *Object-Oriented Software Construction*, 1988; NOT VERIFIED against
  the book text).
- **An orchestrator and a coordinator conduct several responsibilities and execute none:** they
  call, pass results and decide the order. A computation of their own goes to a specialist.
- **A file never calls the file that commands it**; results go up as return values.
- **A coordinator is a folder** named for its subject: `src/<subject>/mod.rs` is the coordinator,
  and it declares each specialist of the folder as a private module (`mod lex;`). The compiler
  then rejects a use of a specialist from outside the folder, and the specialists of one folder
  still use each other. Measured on 2026-12-11 with Rust 1.100.1, in a scratch crate: a file outside
  the folder that names `crate::parse::lex::tokens`, a `pub(crate)` function, fails with E0603,
  "module `lex` is private"; a specialist that uses its sibling builds. The lint
  `clippy::self_named_module_files` keeps the coordinator inside its folder
  ([code standard](../engineering/code-standard.md#lint-levels)).
- **An orchestrator or a coordinator commands from 3 to 5 files directly.** This is a
  **hypothesis** from the capacity of working memory, about four chunks (Cowan, "The magical
  number 4 in short-term memory", *Behavioral and Brain Sciences* 24(1), 2001), not a measurement
  of code. Above five, the files that share a subject go into a coordinator folder; below three,
  no coordinator is born, as a port is born only at its second occurrence. The gate prints the
  count, and P21 records its measurement.
- **An orchestrator that commands every specialist of its context alone is a god file:** the
  bloated controller of GRASP (Larman, *Applying UML and Patterns*, 3rd edition, 2004, chapter 17,
  "Controller"; NOT VERIFIED against the book text).
- **A `lib.rs` of only `mod` and `use` items is outside the two rules above:** it calls nothing,
  so it has no flow ([the diagrams](#the-diagrams)), and what bounds the files it declares is the
  list of what its crate holds in [building blocks](building-blocks.md#the-crates) (the
  maintainer's decision of 2026-12-11, P21). A `lib.rs` with any other item is held to both.
- **No line cap**, per file or per function: a specialist is as long as its responsibility. Per
  function, Clippy's cognitive complexity, with the threshold of the
  [code standard](../engineering/code-standard.md).

## What each file declares

Before a file is written, its responsibility, its role, the file that commands it and its
criticality are decided. Its header ([code standard](../engineering/code-standard.md#comments),
C6) states them:

- **`Responsibility:`** one sentence naming the one design decision the file hides, which is the
  one reason it changes. This is the criterion of information hiding (Parnas, "On the Criteria To
  Be Used in Decomposing Systems into Modules", *Communications of the ACM* 15(12), 1972). An
  orchestrator or a coordinator names the context it conducts.
- **`Role:`** orchestrator, coordinator or specialist.
- **`Commanded by:`** the path of the one file that commands it; `none` only in `lib.rs`.
- **`Criticality:`** every level a defect of the file can reach, at least one, separated by
  commas. The levels follow the risks that already have an owner:

| Level | A defect of the file can | Owner of the risk |
| --- | --- | --- |
| `data` | Lose or corrupt the text or the files of the person | [Persistence](persistence.md), [editing](editing.md) |
| `security` | Cross a boundary of trust | [Threat model](threat-model.md), [processes and trust](processes-and-trust.md) |
| `availability` | Stop or end the core or the IDE | [Failures](failures.md), [execution](execution.md) |
| `degraded` | Worsen a feature with no loss | |

What each level adds to the tests is P20 ([pending decisions](../risks/pending-decisions.md)).

## The diagrams

Each crate has a document of its own, `docs/crates/<crate>.md`, born with the first code of the
crate (the maintainer's decision of 2026-12-11). It holds the diagrams of the crate, and every
responsibility has its diagram:

- **The file graph of the crate:** a `flowchart TD` with one node per file, labeled with its path,
  its `Responsibility:` sentence and its criticality, and one edge `A --> B` for each file A that
  uses file B.
- **The flow of every orchestrator and coordinator:** a `sequenceDiagram` whose participants are
  the files it commands, with the order of the calls and what each one returns. A `lib.rs` whose
  items are only `mod` declarations and `use` re-exports calls nothing, so it has no flow: the
  file graph already shows the files it uses (the maintainer's decision of 2026-12-11).
- **The item graph of every specialist:** a `flowchart LR` with one node per item (function, type,
  trait, `impl`, constant) and one edge for each use between items.
- **The gate writes the file graph and the item graphs** from the code, each between the lines
  `<!-- generated: <name> -->` and `<!-- end generated -->`, and nobody edits them. In the CI it
  runs in check mode and fails on any difference, as `cargo fmt --check` does for the layout. The
  code is the truth of the structure ([rule 2](../README.md#rules-of-this-tree)), and the generated
  block is a view of it that cannot drift. What needs judgment is written by hand: the flows and
  the text around the diagrams.
- **A fixed subset of Mermaid,** so the gate reads the flows and writes the graphs as structure: a
  node is
  `id["label"]`, with the parts of a label separated by `<br/>`; an edge is `-->`; a participant
  is `participant id as label`.

## The life of a responsibility

```mermaid
flowchart LR
    C["created<br/>declared in the header"] --> V["validated<br/>review, by the criteria below"]
    V --> T["tested<br/>the tests that prove it"]
    T --> A["approved<br/>the merge by the maintainer"]
    C -. "same pull request" .-> D["graphs regenerated,<br/>flow written,<br/>in docs/crates"]
    D --> A
```

A responsibility enters the diagrams in the pull request that creates it and leaves them in the
one that removes it. The merge is its approval, and the gate fails a pull request whose diagrams
differ from the code, so no approved responsibility is missing from them
([definition of done](../engineering/definition-of-done.md#every-change)).

## How review judges one responsibility

No tool decides whether parts of a file belong together; review does, against the declaration:

1. **Every item serves the sentence.** A function, type, trait, `impl` or constant that needs
   another sentence goes to the file that sentence describes, or to a new file with its own
   declaration.
2. **The sentence names one subject.** "And" between two subjects that change for different
   reasons means two files; "and" inside one subject, such as "parses and validates the header",
   does not.
3. **The items form one group.** Items that split into groups that never use each other are as
   many responsibilities as groups; items that use the same type of the file count as one group.
4. **A change outside the sentence is visible.** A diff that changes the file for a reason its
   sentence does not cover either moves that code or rewrites the sentence and the diagrams in the
   same pull request, where review sees it.
5. **The role holds.** A specialist commands nobody but specialists below it; an orchestrator or a
   coordinator holds no specialized work.

The gate prints, for each file a pull request changes, its public items, the files and crates it
uses and the groups of its item graph. These are signals for review and fail nothing: no number
decides meaning ([FM-15](../risks/failure-modes.md)).

## What enforces each rule

| Rule | Mechanism | State |
| --- | --- | --- |
| Every `.rs` file has `Responsibility:`, `Role:`, `Commanded by:`, `Criticality:` and `Documented in:` | The gate of file roles | Approved, to be written |
| No cycle between files; no file uses the file that commands it or one above that; `Commanded by:` names a file that uses it | The same gate | Same |
| The file graph equals the real uses between the files, each node repeats the sentence and the criticality of the header, and the item graph of a specialist equals its items and their uses | The same gate writes both graphs; in check mode it fails on a difference | Same |
| The participants of a flow are the files the orchestrator or coordinator uses; a `lib.rs` of only `mod` and `use` items has no flow | The same gate | Same |
| The comment of an extension's registration repeats the criticality of its header | The same gate | Same |
| The order and the returns of a flow match the code | Review | |
| One responsibility per specialist | Review, by the criteria above | |

The gate parses the Rust source and the Mermaid blocks; it never searches text (FM-15). A use is a
`use` item or a path in the code, such as `crate::clock::now()`. It is a crate of the workspace,
`tools/file-roles/` ([directories](building-blocks.md#the-directories)), and it enters the CI by
the method of [gates](../engineering/gates.md#the-method) with the second crate of the core, the
first of `crates/` after `base`, together with the check of the crate graph; it then runs over
`base` too. Its corpus holds the
hard forms: a `use` inside a function, a `pub use`, `use super::*`, a path with no `use`, a
`#[cfg(test)]` module and a path inside a macro. A glob import outside a test module never reaches
it: Clippy rejects it ([code standard](../engineering/code-standard.md#lint-levels)). The glob of
a test module, `use super::*`, brings the items and the imports of its own file, which are all
named, so the gate resolves it by reading that file. Which parser it uses is P22, decided with its
corpus ([pending decisions](../risks/pending-decisions.md)).

[kernel-style]: https://github.com/torvalds/linux/blob/master/Documentation/process/coding-style.rst
