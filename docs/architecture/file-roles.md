# File roles

Owner: how the files inside a crate are ranked, what each Rust file declares about itself, the
diagrams that describe the files and their flow, how review judges one responsibility, and what
enforces each rule. Which crates exist and who may use whom are in
[building blocks](building-blocks.md); the form of the header is in
[code standard](../engineering/code-standard.md#comments).

State: the three roles were approved by the maintainer on 2026-11-23; the declaration, the
diagrams and the review criteria by the maintainer's decision of 2026-12-10. No crate exists yet,
and the gate of file roles is not written.

## The problem, before the solution

A god file gathers responsibilities that have no reason to live together: the file grows because
it was the closest one, not because its parts belong to one subject. A line cap does not find it:
a file of 150 lines can mix three subjects, and a specialist of 900 lines can hold one. Rust has no
class, so the unit of responsibility is the module, one file. What finds a god file is an explicit
declaration of what each file is for, tools that check everything structural about it, and a
review that judges the meaning of the code against the declaration.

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

- **A file never calls the file that commands it**; results go up as return values.
- **An orchestrator and a coordinator do no specialized work:** they call, pass results and decide
  the order. A computation of their own goes to a specialist.
- **A coordinator is born when the direct command of the orchestrator grows, never before**, as a
  port is born at its second occurrence. The number of direct subordinates that calls for one is
  measured once there is code.
- **An orchestrator that commands every specialist of its context alone is a god file:** the
  bloated controller of GRASP (Larman, *Applying UML and Patterns*, 3rd edition, 2004, chapter 17,
  "Controller"; NOT VERIFIED against the book text).
- **No line cap**, per file or per function: a specialist is as long as its responsibility. Per
  function, Clippy's cognitive complexity, with the threshold of the
  [code standard](../engineering/code-standard.md).

## What each file declares

Before a file is written, its responsibility, its role and the file that commands it are decided.
Its header ([code standard](../engineering/code-standard.md#comments), C6) states them:

- **`Responsibility:`** one sentence naming the one design decision the file hides, which is the
  one reason it changes. This is the criterion of information hiding (Parnas, "On the Criteria To
  Be Used in Decomposing Systems into Modules", *Communications of the ACM* 15(12), 1972).
- **`Role:`** orchestrator, coordinator or specialist.
- **`Commanded by:`** the path of the one file that commands it; `none` only in `lib.rs`.
- **`Layout:`** above 200 lines of code: each section, what it does and whom it talks to. The body
  has a divider per section.

## The diagrams

Each crate is described in the document its files name in `Documented in:`, in a section
`## Files of <crate>` with Mermaid diagrams:

- **The file graph, for every crate,** even one of a single file: a `flowchart TD` with one node
  per file, labeled with its path from the repository root, and one edge `A --> B` for each file A
  that uses file B.
- **The flow of every orchestrator and coordinator:** a `sequenceDiagram` or a `flowchart` of the
  order in which it calls the files it commands and what each one returns.
- **The sections of a file above 200 lines,** as its `Layout:` lists them.
- **A diagram changes in the same pull request as the code it describes.**

## How review judges one responsibility

No tool decides whether parts of a file belong together; review does, against the declaration:

1. **Every item serves the sentence.** A function, type, trait, `impl` or constant that needs
   another sentence goes to the file that sentence describes, or to a new file with its own
   declaration.
2. **The sentence names one subject.** "And" between two subjects that change for different
   reasons means two files; "and" inside one subject, such as "parses and validates the header",
   does not.
3. **The items form one group.** Items that split into groups that never use each other are as
   many responsibilities as groups.
4. **A change outside the sentence is visible.** A diff that changes the file for a reason its
   sentence does not cover either moves that code or rewrites the sentence and the diagrams in the
   same pull request, where review sees it.
5. **The role holds.** A specialist commands nobody but specialists below it; an orchestrator or a
   coordinator holds no specialized work.

The gate prints, for each file a pull request changes, its lines of code, its public items, the
files and crates it uses and its groups of items that never use each other. These are signals for
review and fail nothing: no number decides meaning ([FM-15](../risks/failure-modes.md)).

## What enforces each rule

| Rule | Mechanism | State |
| --- | --- | --- |
| Every `.rs` file has `Responsibility:`, `Role:`, `Commanded by:` and `Documented in:`; above 200 lines of code, `Layout:` | The gate of file roles | Approved, to be written |
| No cycle between files; no file uses the file that commands it or one above that; `Commanded by:` names a file that uses it | The same gate | Same |
| The file graph in the document equals the real uses between the files of the crate | The same gate | Same |
| Every orchestrator and coordinator has its flow diagram, and every file above 200 lines its section diagram | The same gate, for presence | Same |
| A flow diagram matches what the code does | Review | |
| One responsibility per file | Review, by the criteria above | |

The gate parses the Rust source and the Mermaid blocks; it never searches text (FM-15). A use is a
`use` item or a path in the code, such as `crate::clock::now()`. It enters the CI by the method of
[gates](../engineering/gates.md#the-method), and its corpus holds the hard forms: a `use` inside a
function, a `pub use`, `use super::*`, a path with no `use`, a `#[cfg(test)]` module and a path
inside a macro. Which parser it uses is decided with its corpus.
