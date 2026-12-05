# ADR-0002: The core owns the truth, and the reference IDEs are the oracle

Owner: why the core owns every fact of the IDE and the text of every open document, why the
frontend has no domain logic, and why the reference IDEs decide the behavior and its acceptance.
How an edit travels is in [editing](../architecture/editing.md); what each component decides is
in [context](../architecture/context.md#what-each-component-decides).

- **Status:** accepted.
- **Decided by the maintainer:** 2026-11-23 (the core owns the truth; the frontend has no domain
  logic; the editor is a ready component); 2026-11-25 (the reference IDEs as the oracle of
  acceptance); 2026-11-26 (a known defect of a reference is not copied).

## Context

- **Many parts of an IDE consume the same facts:** the views, the language server, the draft, the
  disk, the build, the tests and a command-line client. When two of them hold their own copy of a
  fact or of a rule, the copies drift apart ([FM-12 and FM-14](../risks/failure-modes.md)).
- **The text of a document is the largest of those facts.** When the editing component owns it,
  every other consumer is fed the whole file at every keystroke (FM-01, FM-03).
- **The behavior of an IDE has mature references.** A behavior designed from nothing has no oracle
  for its acceptance test, and a review can only compare it with an intention.

## Decision

1. **The core owns every fact:** rules, state, versions, effective paths, trust and persistence.
   The frontend shows what the core asserts and sends the person's intent. The test of every
   function of the frontend: *if a command-line client would need the same logic, it belongs to
   the core.*
2. **The core owns the text of every open document.** The editing component applies a keystroke
   to its copy at once and sends the delta with its base version. The core is the truth for the
   disk, the draft, the language server and every edit; its own text changes reach the frontend
   as proposals on a base version; a divergence is resolved from the core's text
   ([editing](../architecture/editing.md#who-owns-what)).
3. **The editor is a ready component** (P06), and a file beyond a size limit degrades in a
   declared way ([size limits](../architecture/editing.md#size-limits)).
4. **The behavior and its acceptance come from the reference IDEs**
   ([vision and scope](../product/vision-and-scope.md#the-reference-ides)), each cited with its
   version and its source. A known defect of a reference is not copied: the requirement states
   the divergence and its reason. Where no reference has the behavior, the test proves the
   expected behavior and how each failure is handled.

## Reasons

| Decision | Reason |
| --- | --- |
| 1 | One owner per fact: a rule written once in the core serves the frontend, a command-line client and the tests, and a change of the rule changes one crate. It is the criterion of the [tree](../README.md#how-the-tree-is-split), applied to the code |
| 2 | The keystroke stays local: the component draws it without waiting for the core, and the core works per delta, in proportion to the change (NFR-EDIT-01, NFR-EDIT-02) |
| 2 | The draft, the write to disk and the language server need the text where they live, in the core (NFR-DUR-01, FR-LSP-01) |
| 3 | Input methods, accessibility, the clipboard and undo come with a ready component ([editing](../architecture/editing.md#the-component)) |
| 4 | An acceptance test checks an observable result against a behavior that exists, cited with a version, instead of an intention ([test strategy](../engineering/test-strategy.md#acceptance-against-the-reference-ide)) |
| 4 | A defect of a reference copied as behavior would pass its own acceptance test; stating the divergence keeps the defect out and its reason in sight |

## Consequences

- **Two copies of the text exist,** the component's and the core's. The editing protocol keeps
  them in step (P05), and the contract carries only intent, deltas and facts
  ([contract](../architecture/contract.md#the-contract)).
- **The split of the text has no reference:** no reference IDE splits it this way, so FR-ED-01 is
  own behavior, accepted by a property test
  ([functional requirements](../requirements/functional.md)).
- **The frontend still decides** its transport, the correlation of a response, its own deadline
  and the life of a response: those are not domain logic
  ([context](../architecture/context.md#what-each-component-decides)).
- **Every requirement names its reference** with the IDE, the version and the source; the
  reference of a later level is checked again when that level is planned
  ([levels](../requirements/functional.md#levels)).
- **A capability that no reference has** needs the stronger test: the expected behavior, and the
  handling of each of its failures.
