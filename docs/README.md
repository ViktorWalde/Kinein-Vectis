# Kinein Vectis documentation

Owner: the map of this tree, the criterion that splits it into files, and the rules every file
follows.

## How the tree is split

The skeleton is the twelve sections of arc42 ([arc42 overview](https://arc42.org/overview)). The
criterion that splits it into files is information hiding: each file owns one body of facts or one
decision that is likely to change, and the other files depend on its section, not on a copy of it
(D. L. Parnas, "On the Criteria To Be Used in Decomposing Systems into Modules", *Communications
of the ACM* 15(12), 1972). A change of a decision therefore changes one file.

| arc42 section | Owner in this tree |
| --- | --- |
| 1. Introduction and goals | [product/vision-and-scope.md](product/vision-and-scope.md), [requirements/functional.md](requirements/functional.md) |
| 2. Constraints | [product/constraints.md](product/constraints.md) |
| 3. Context and scope | [architecture/context.md](architecture/context.md) |
| 4. Solution strategy | [decisions/](decisions/), ADR-0001 and ADR-0002 |
| 5. Building block view | [architecture/building-blocks.md](architecture/building-blocks.md), [architecture/file-roles.md](architecture/file-roles.md), and `crates/<crate>.md` for each crate, from its first code: [crates/base.md](crates/base.md) |
| 6. Runtime view | [architecture/execution.md](architecture/execution.md) and the state machine in each owner |
| 7. Deployment view | [architecture/context.md](architecture/context.md), [architecture/persistence.md](architecture/persistence.md) |
| 8. Crosscutting concepts | the rest of [architecture/](architecture/); the user interface in [frontend/](frontend/); development in [engineering/](engineering/) |
| 9. Architecture decisions | [decisions/](decisions/) |
| 10. Quality requirements | [requirements/quality.md](requirements/quality.md) |
| 11. Risks and technical debt | [risks/](risks/) |
| 12. Glossary | [glossary.md](glossary.md) |

## The map

The tree is a hierarchy: this file, one directory per area, one file per question, one `##`
section per subject.

```mermaid
flowchart TD
    INDEX["docs/README.md<br/>map and rules"]
    INDEX --> GLOSSARY["glossary.md"]
    INDEX --> PRODUCT["product/"]
    INDEX --> REQ["requirements/"]
    INDEX --> ARCH["architecture/"]
    INDEX --> CRATES["crates/"]
    INDEX --> FRONT["frontend/"]
    INDEX --> DEC["decisions/"]
    INDEX --> RISKS["risks/"]
    INDEX --> ENG["engineering/"]
```

| File | Question it answers |
| --- | --- |
| [glossary.md](glossary.md) | What each term of the domain means, and which name the code gives it |
| **Product** | |
| [product/vision-and-scope.md](product/vision-and-scope.md) | What Kinein Vectis is, for whom, its quality goals, its principles and its scope |
| [product/constraints.md](product/constraints.md) | What the project may not choose freely: language, platform, licenses, the machine of reference, the way of working |
| **Requirements** | |
| [requirements/functional.md](requirements/functional.md) | What the IDE does, at which level, which reference IDE each capability follows and which test accepts it |
| [requirements/quality.md](requirements/quality.md) | Within which measured limits: time, memory, security, durability, engineering quality |
| **Architecture** | |
| [architecture/context.md](architecture/context.md) | Which processes exist, who decides what, and what the IDE exchanges with the outside |
| [architecture/building-blocks.md](architecture/building-blocks.md) | Which crates the core has, their ranks, the ports and where an extension lives |
| [architecture/file-roles.md](architecture/file-roles.md) | The role of each file inside a crate, what it declares, its criticality, the diagram of each responsibility and how review judges it |
| [architecture/execution.md](architecture/execution.md) | Where work runs, who owns each piece of data, deadlines, cancellation and the life of a job |
| [architecture/processes-and-trust.md](architecture/processes-and-trust.md) | How a process is born, what an untrusted workspace may do, and how a workspace gains trust |
| [architecture/external-processes.md](architecture/external-processes.md) | How a process the core runs lives and is stopped, and the life of an LSP session |
| [architecture/contract.md](architecture/contract.md) | The contract between the UI and the core, how it changes, and the life of the core process |
| [architecture/editing.md](architecture/editing.md) | Who owns the text of a document, how an edit travels, how a large file degrades |
| [architecture/text-and-positions.md](architecture/text-and-positions.md) | How bytes become text, how lines end, the unit of each position, and who converts |
| [architecture/persistence.md](architecture/persistence.md) | Where each file of the IDE lives, how it is written, and how much text a crash can lose |
| [architecture/failures.md](architecture/failures.md) | How each boundary fails, the cause the core names, its answer and its test |
| [architecture/threat-model.md](architecture/threat-model.md) | What the IDE protects, from whom, the defense of each threat by STRIDE and the accepted risks |
| **Crates** | |
| [crates/base.md](crates/base.md) | The files of the crate `kinein-base`, the responsibility and the role of each one, and the diagrams of each responsibility |
| **Frontend** | |
| [frontend/visual-language.md](frontend/visual-language.md) | The colors, type, spacing, shapes, icons and motion of the interface |
| [frontend/shell.md](frontend/shell.md) | How the window looks: its areas, the header, the rails, the status bar, the menus and the dialogs |
| [frontend/components.md](frontend/components.md) | The anatomy, states and measures of each shared component |
| [frontend/editor-view.md](frontend/editor-view.md) | How the editor area looks |
| [frontend/workspace-and-panels.md](frontend/workspace-and-panels.md) | The start screen, the workspace tree and the bottom panels |
| **Decisions** | |
| [decisions/ADR-0001-rust-and-slint.md](decisions/ADR-0001-rust-and-slint.md) | Why Rust for the whole IDE, the core first, the Slint frontend with the same look, and the order of the languages |
| [decisions/ADR-0002-the-core-owns-the-truth.md](decisions/ADR-0002-the-core-owns-the-truth.md) | Why the core owns every fact and the text, and why the reference IDEs are the oracle |
| [decisions/ADR-0003-one-toolchain-image.md](decisions/ADR-0003-one-toolchain-image.md) | Why the CI and the development box run one toolchain image, and how it is consumed and changed |
| **Risks** | |
| [risks/failure-modes.md](risks/failure-modes.md) | Which failure modes an IDE of this kind is known to fall into, and the rule that prevents each one |
| [risks/pending-decisions.md](risks/pending-decisions.md) | What is still the maintainer's decision, with the recommendation |
| **Engineering** | |
| [engineering/code-standard.md](engineering/code-standard.md) | The Rust rules of the project, the comment standard and what enforces each rule |
| [engineering/silent-defects.md](engineering/silent-defects.md) | The defects the Rust compiler does not reject, and the defense against each one |
| [engineering/toolchain-and-build.md](engineering/toolchain-and-build.md) | The pinned toolchain, the Cargo workspace, the profiles, the hardening and the development box |
| [engineering/static-analysis.md](engineering/static-analysis.md) | How Clippy and rustfmt run over the code of the project |
| [engineering/supply-chain.md](engineering/supply-chain.md) | The policy that admits a dependency, the inventory of what comes from outside and the check of the dependency graph |
| [engineering/test-strategy.md](engineering/test-strategy.md) | The test layers, the checks that need a nightly toolchain, the acceptance against the reference IDEs and the performance measurements |
| [engineering/gates.md](engineering/gates.md) | The order of the gates, the CI, and how a gate proves that it works |
| [engineering/definition-of-done.md](engineering/definition-of-done.md) | When a change or a milestone may be called done, and the scopes a pull request is built in |

Reading order for a newcomer: this file, [product/vision-and-scope.md](product/vision-and-scope.md),
[architecture/context.md](architecture/context.md),
[architecture/building-blocks.md](architecture/building-blocks.md),
[architecture/file-roles.md](architecture/file-roles.md),
[engineering/code-standard.md](engineering/code-standard.md) and
[engineering/definition-of-done.md](engineering/definition-of-done.md). The others are read when
their subject comes up, one section at a time.

## Rules of this tree

1. **One fact, one owner.** When a fact already has an owner here, the other files link to its
   section.
2. **A rule a tool enforces lives in the tool.** The document says which tool enforces it and why;
   it does not repeat the list of lints or options. The Cargo manifests, the tool configuration
   files and the tests are the truth.
3. **Every technical claim says where it came from:** measured (with date and method), read (with
   file and line), primary source (with a link) or **hypothesis**. What nobody checked is marked
   NOT VERIFIED.
4. **A new file only at the maintainer's request.** A new subject first enters as a section of the
   closest owner.
5. **Decisions** live in `decisions/` as ADRs, numbered from ADR-0001 in order. A number never
   names two decisions.
6. **At most 100 columns per line**, and each subject in a `##` section whose title stands on its
   own. The width is the one rustfmt gives code by default
   ([`max_width`](https://github.com/rust-lang/rustfmt/blob/main/Configurations.md#max_width)). A
   table row, a Mermaid block, a link reference definition and a line that holds only a link too
   long to fit are exempt. The width is checked by `markdownlint-cli2` in the CI
   ([gates](engineering/gates.md#the-ci)). A file has no limit of lines: it is divided by its
   questions (rule 9), never by its length.
7. **The first lines name the owner.** The reader decides from them whether the file is needed,
   and then reads only the section needed.
8. **State, not history.** A file says what holds and where it came from; how it got there belongs
   in the commit message. What leaves the project leaves the documents entirely, with no note that
   it was removed. The exception is the record of the gate measurements, which is the proof of each
   gate ([gates](engineering/gates.md)).
9. **No god document.** A file answers the one question the map gives it, and its Owner line
   (rule 7) states that question. Every `##` section serves it; a section that answers a second
   question goes to the owner of that question, or to a new file the maintainer approves. This is
   the rule of [file roles](architecture/file-roles.md#how-review-judges-one-responsibility),
   applied to a document.
10. **English, technical and objective.** Each file is product documentation for a contributor: no
    report addressed to a person, no narration of how the text was produced. The maintainer is
    "the maintainer", never a name or a user name.
11. **Diagrams where there is structure.** Structure, flow, dependency, state and sequence get a
    Mermaid diagram, which GitHub renders with no extra tool; the text explains what the diagram
    cannot.

Of rules 6 to 11, a tool checks only the width of rule 6 (`markdownlint-cli2`); the review checks
the rest.
