# Editing

Owner: the editing component, who owns the text of a document, how an edit travels between the
frontend and the core, how a large file degrades, the life of a document and how the editor is
accepted. It prevents [FM-01, FM-02, FM-03 and FM-11](../risks/failure-modes.md).

## The component

The editor is a ready component in the frontend process, chosen by P06
([pending decisions](../risks/pending-decisions.md)). A solid ready component is used wherever one
exists; what no component brings is built, with the reason written in this file.

| Need | Comes from |
| --- | --- |
| Input, selection, clipboard, undo, input methods, accessibility | The component (P06) |
| Highlighting | tree-sitter in the core, with the Rust grammar `tree-sitter-rust`, the one Zed uses ([Rust in Zed](https://zed.dev/docs/languages/rust)); the frontend draws the ranges the core sends |
| Completion, diagnostics, navigation, rename, code actions | rust-analyzer, through the LSP client of the core (P11) |
| Line numbers, diagnostic marks, folding, multiple cursors, split view | Each one enters only with a requirement, drawn by the frontend and fed by the core |

What the Slint documentation states, read on 2026-12-05 (the pages of the next, unreleased version):

- `TextInput` and the `TextEdit` widget select "between two UTF-8 offsets"
  (`set-selection-offsets`).
- `TextInput` has `edited()`, with no argument; `TextEdit` has `edited(string)`, whose example
  prints the text it receives
  ([TextEdit](https://docs.slint.dev/latest/docs/slint/reference/std-widgets/views/textedit/)).
- Neither page states a color or a style per range of text. `StyledText` renders "bolded,
  underlined and colored sections" from CommonMark with HTML tags
  ([StyledText](https://docs.slint.dev/latest/docs/slint/reference/elements/styledtext/)); the
  version that brings it is not stated. The issues "Rich text editor" (#2723) and #1325 are open;
  #10928, a code editor built by the community, was closed on 2026-03-02 and is not evaluated.

The criteria of P06 follow from this file: the component reports each edit as a position and a
length, not as the whole text, or every keystroke costs the whole file (FM-03); it draws each range
the core sends in the color of its kind ([visual language](../frontend/visual-language.md#code));
it reaches the limits of NFR-EDIT-02.

## Size limits

The method of the JetBrains IDEs: each file falls in a tier by its size, and the person is told
when a file leaves the full tier, with the limit and the actual size
([CLion: File size and length limits][clion-limits]).
The core decides the tier from the size on disk and the limits in the settings (FR-SET-01); the
frontend shows the notice and lets the person raise the limit.

```mermaid
flowchart TD
    OPEN["open a file"] --> SIZE{"size on disk"}
    SIZE -->|"up to the code insight limit"| FULL["full tier<br/>editing, highlighting, LSP"]
    SIZE -->|"up to the opening limit"| PLAIN["editing only<br/>no highlighting, no LSP,<br/>a notice with the limit and the size"]
    SIZE -->|"above the opening limit"| NONE["not opened in the editor<br/>a notice with the limit and the size"]
```

| Limit | JetBrains default | Kinein |
| --- | --- | --- |
| Opening | 20,000 KB (`idea.max.content.load.filesize`) | Set by the measurement of the component |
| Code insight | 2,500 KB (`idea.max.intellisense.filesize`) | Set by the measurement; the full tier covers at least the 40,000-line reference file |

- The method is adopted; the values come from the measurement of the component and of the core.
- In every tier where the file opens, the versions, the draft and the guarded write hold.
- Before the size, the content of the file decides whether it opens for editing
  ([text and positions](text-and-positions.md#file-content)).

## Who owns what

| Responsibility | Owner | The others |
| --- | --- | --- |
| Text and version of the document | The core | The frontend holds the copy it shows and never decides a version |
| A keystroke | The frontend applies it to its copy at once and sends the delta with its base version, in line and byte column ([units](text-and-positions.md#between-the-ui-and-the-core)) | The core applies the deltas in order; a typed delta is never refused |
| A text change of the core (format, rename, fix) | The core proposes it with its base version | The frontend applies it only on that base, and the change reaches the core as an ordinary delta; on another base it refuses, and the core computes again |
| A divergence between the copy and the document | The core: its text and version replace the copy | None |
| Writing the file | The core, with the guarded write of [persistence](persistence.md) | The frontend sends the intent |
| Draft and recovery | The core, from its document, with a maximum delay (NFR-DUR-01) | None |
| Highlighting, diagnostics, completion | The core, for a named version | The frontend discards a result for an older version |
| The LSP session and the document sync | The core: one session per root, each open document synchronized by incremental `didChange` from the deltas | None |
| Cursor, selection, scroll | The frontend (presentation) | The core receives the position when a request needs it |

The core's document changes only through the stream of deltas, so it has a single writer.

## An edit

```mermaid
sequenceDiagram
    participant P as person
    participant F as frontend, editor
    participant C as core, editor crate
    participant L as rust-analyzer
    P->>F: keystroke
    F->>F: apply to the copy, draw the frame
    F->>C: delta on base version n
    C->>C: apply, version n+1, schedule the draft
    C-->>F: acknowledgment of version n+1
    C->>L: incremental didChange, version n+1
    C-->>F: highlighting and diagnostics of version n+1
```

## A text change of the core

```mermaid
sequenceDiagram
    participant F as frontend, editor
    participant C as core
    C->>F: proposal on base version n
    alt the copy is on version n
        F->>F: apply to the copy
        F->>C: delta on base version n
    else the copy is on a later version
        F-->>C: refused, stale base
        C->>C: compute again on the current version
    end
```

- No message after the opening carries the whole document (NFR-EDIT-01). The exception is the
  resynchronization after a divergence, which is recorded as a defect.
- The shape of a delta, the detection of a divergence and the replay of the deltas the draft does
  not have after a crash of the core belong to the editing protocol, by ADR (P05).

## The life of a document

The core runs this machine for each open document. It follows IntelliJ IDEA 2026.3 (branch `263`):
a document with no unsaved edit reloads in silence when its file changes, and one with unsaved edits
gets a conflict, with the choice of the disk or the memory version and their diff
(`FileDocumentManagerImpl.contentsChanged`, `MemoryDiskConflictResolver`); the file is checked
before each write (`doSaveDocument`); closing an editor neither saves nor asks; the editors of a
deleted file close (`FileEditorManagerImpl.beforeFileDeletion`). The draft is the core's own
(NFR-DUR-01). A cell with "—" keeps the state and records the event.

```mermaid
stateDiagram-v2
    [*] --> Clean: no newer draft
    [*] --> Modified: newer draft, file unchanged since its base
    [*] --> Conflict: newer draft, file changed since its base
    Clean --> Modified: edit
    Modified --> Saving: save trigger
    Saving --> Clean: written, no later edit
    Saving --> Modified: written with later edits, or write failed
    Modified --> Conflict: disk changed
    Saving --> Conflict: disk changed
    Conflict --> Clean: load disk
    Conflict --> Modified: keep memory
    Clean --> Closed: editor closed, or deleted
    Modified --> Closed: deleted, draft kept
    Saving --> Closed: deleted, draft kept
    Conflict --> Closed: deleted, draft kept
    Closed --> [*]
```

| State | edit | save trigger | written | write failed | disk changed | load disk | keep memory | deleted | editor closed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Clean | Modified | — | — | — | Clean, reloaded in silence | — | — | Closed | Closed |
| Modified | Modified | Saving | — | — | Conflict | — | — | Closed, draft kept | Modified |
| Saving | Saving | — | Clean, or Modified with later edits | Modified, with the error | Conflict, nothing written | — | — | Closed, draft kept | Saving |
| Conflict | Conflict | Conflict, nothing written | — | — | Conflict, with the new disk version | Clean, draft discarded | Modified, on the disk version as the base | Closed, draft kept | Conflict |
| Closed | — | — | — | — | — | — | — | — | — |

- **Save triggers,** as in IntelliJ: the window loses focus, before a build, run, test or check,
  closing the workspace, and exit (`GeneralSettings.autoSaveFiles`, `SaveAndSyncHandlerImpl`);
  saving after inactivity is a setting, off by default, of 15 s (`autoSaveIfInactive`,
  `inactiveTimeout`). The person's save writes every modified document.
- **deleted** is any removal of the file that the IDE did not do; the draft of a document with
  unsaved edits stays, with the offer to write the file again from it. A rename or a move by the
  IDE changes the path and keeps the state. A document whose editor is closed closes at Clean.
- **Opening** with a draft newer than the file gives Modified when the file did not change since
  the base of the draft, and Conflict when it did. A read-only document (FR-ED-05) refuses every
  edit and stays Clean.
- **What the person sees:** the unsaved mark, the conflict with the diff of the two versions, a
  write error, and the offer to write a deleted file again from its draft.
- **Acceptance:** a table test with a fake file system drives every cell; mutants that write in
  Conflict, skip the check before the write, or drop the draft of a deleted document fail it.

## Acceptance

1. **The component alone**, before the integration: the component of P06 with no contract, at
   1280x800, at the four reference sizes and at the opening limit, by the method of the
   [test strategy](../engineering/test-strategy.md#performance). Its measurement on the machine of
   reference is the reference of NFR-EDIT-02.
2. **The integrated product**, by the same method, within the limits of NFR-EDIT-02. A missed limit
   goes back to the maintainer with the measurement.
3. **Input methods** with fcitx5 or ibus: the preedit at the cursor and the right committed text.
4. **Accessibility** through AT-SPI: the whole document, the cursor and the selection.
5. **A property test:** after random deltas and proposals, the copy of the frontend and the document
   of the core are equal, and a proposal on a stale base is refused.
6. **Crash:** NFR-DUR-01, with `kill -9` on the frontend and on the core.
7. **Tiers:** a file one byte below and one byte above each limit falls in the right tier, and the
   notice states the limit and the size (NFR-EDIT-03).

## NOT VERIFIED

- No candidate of P06 has been measured, so NFR-EDIT-02 has no reference number yet.
- Whether the string of `TextEdit`'s `edited` is the whole text: the documentation shows only an
  example.
- Which Slint release brings `StyledText`, and whether its links or images open a connection.
- Input methods and AT-SPI on a Slint component.

[clion-limits]: https://www.jetbrains.com/help/clion/configuring-file-size-limit.html
