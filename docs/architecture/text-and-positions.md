# Text and positions

Owner: how the bytes of a file become the text of a document, how its lines end, which unit each
component counts a position in, and where the core converts between units.

The core counts in UTF-8 bytes (the maintainer's decision of 2026-11-24), and so does the frontend:
between the frontend and the core a position is a line and a byte column, both from 0 (the
maintainer's decision of 2026-12-05). Every other unit exists only at the boundary with a tool, and
the core is the only converter.

```mermaid
flowchart LR
    DISK["file on disk<br/>UTF-8, LF or CRLF"] <--> CORE["core<br/>UTF-8 bytes, lines split on LF"]
    UI["frontend<br/>line, byte column"] <-->|"deltas, ranges, proposals"| CORE
    CORE <-->|"utf-8, negotiated"| LSP["rust-analyzer"]
    CORE <-->|"bytes"| TS["tree-sitter"]
    RUSTC["rustc<br/>line, scalar column"] --> CORE
    CORE <-->|"UTF-16 columns"| DAP["debug adapter"]
```

## The unit of each component

| Component | Line | Column | Source |
| --- | --- | --- | --- |
| Slint text elements | — | UTF-8 byte offsets: "Selects the text between two UTF-8 offsets" | [TextInput](https://docs.slint.dev/latest/docs/slint/reference/keyboard-input/textinput/), read on 2026-12-05 |
| LSP 3.17 | From 0; `\n`, `\r\n` and `\r` end a line | Negotiated: `utf-8`, `utf-16` ("the default and must always be supported") or `utf-32` | [LSP 3.17](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/), "Position" and "Text Documents" |
| rust-analyzer | From 0 | `utf-8` or `utf-32` when the client offers either, the first in the client's order; otherwise `utf-16`. "NB: intentionally prefer just about anything else to utf-16" | `crates/rust-analyzer/src/lsp/capabilities.rs`, `negotiated_encoding`, branch `master`, read on 2026-12-05 |
| tree-sitter 0.27.2 | The number of `\n` before the position, from 0 | Bytes from the start of the line | `docs/src/using-parsers/2-basic-parsing.md`, lines 74 to 77, v0.27.2 |
| `rustc`, JSON diagnostics | From 1 | Unicode scalar values from 1: "Character offsets are offsets of Unicode Scalar Values"; `byte_start` is a byte offset in the file, from 0 | [JSON output](https://doc.rust-lang.org/rustc/json.html) |
| Debug Adapter Protocol | From 1 or 0, by `linesStartAt1` | UTF-16 code units, from 1 or 0 by `columnsStartAt1` | [DAP specification](https://microsoft.github.io/debug-adapter-protocol/specification) |

From the C level, measured on 2026-11-30 on the machine of reference: clangd 22.1.2 takes `utf-8`
when the client offers it; Clang 22.1.2 reports byte columns from 1; GCC 16.2.0 reports display
columns from 1, where a tab reaches the next multiple of `-ftabstop` (8 by default) and a wide
character counts 2, in its text and in its SARIF output alike. The measurement: one C file, an
undeclared identifier after each prefix, the 1-based column of the identifier.

| Prefix | Byte | UTF-16 | Scalar | GCC | Clang |
| --- | --- | --- | --- | --- | --- |
| `/*中*/ int a = ` | 17 | 15 | 15 | 16 | 17 |
| `/*😀*/ int b = ` | 18 | 16 | 15 | 16 | 18 |
| a tab, then `int c = ` | 10 | 10 | 10 | 17 | 10 |
| `/*é*/ int d = ` | 16 | 15 | 15 | 15 | 16 |

The scalar column is computed from the prefix, not measured with `rustc`.

## Inside the core

- The text of a document is UTF-8: "Rust libraries may assume that string slices are always valid
  UTF-8" ([str](https://doc.rust-lang.org/std/primitive.str.html)). A position is a `ByteOffset`,
  or a `LineIndex` with a `ByteColumn`. Each version has an index of the byte offsets where lines
  start.
- The disk, tree-sitter, rust-analyzer and the frontend count bytes, so the path of a keystroke
  converts nothing. Zed keeps UTF-8 in its rope with the UTF-16 length beside it (zed v1.29.3,
  `crates/rope/src/rope.rs`, `TextSummary`).
- A conversion runs per line: the line from the index, then a walk along that line. Its cost is the
  search in the index plus the length of the line.
- The units are types of `base`: `LineIndex`, `ByteOffset`, `ByteColumn`, `Utf16Column`,
  `ScalarColumn` and, from the C level, `DisplayColumn`. A position never crosses a crate as a bare
  integer ([code standard](../engineering/code-standard.md)).

## Between the UI and the core

- Every position on the wire with the frontend is a line and a byte column, from 0.
- A delta carries the base version, the start (line and byte column), the number of bytes removed
  and the inserted text; the core resolves the end on the text of its base version. The whole shape
  belongs to the editing protocol (P05).
- **A criterion of P05:** Slint reports a position as a UTF-8 offset in the whole text
  ([TextInput](https://docs.slint.dev/latest/docs/slint/reference/keyboard-input/textinput/)), so
  the frontend turns an offset into a line and a byte column, in the same unit. P05 keeps that work
  proportional to the edit, not to the file (FM-03): an index of line starts in the frontend, or an
  offset on the wire.
- A delta that does not fit its base (a line past the end, a column past the line, a column inside
  the bytes of one character) is a divergence, resolved from the core's text
  ([editing](editing.md#who-owns-what)).
- Everything the core sends to the frontend (highlighting, diagnostics, proposals) is in the same
  unit.

## Between the core and the tools

| Tool | Rule |
| --- | --- |
| LSP server | The client offers `["utf-8", "utf-16"]`. rust-analyzer takes `utf-8`, with no conversion; a server that answers nothing runs on `utf-16`, converted per line |
| tree-sitter | UTF-8 input; each edit in bytes and points (`TSInputEdit`) |
| `rustc` | The line and the scalar column, converted per line. Not `byte_start`: it counts the bytes of the file, where a CRLF file has one byte more per line than the document |
| Debug adapter | UTF-16 columns, converted per line, with `linesStartAt1` and `columnsStartAt1` stated by the client |
| From the C level | Clang: byte columns, as they are. GCC: display columns, converted with the `-ftabstop` of the compile command; with a non-ASCII character before the column, only the line is kept, since a guessed column is worse than none. The SARIF output of GCC is not a source of columns |

## Line endings

- The core's document holds `\n` only. It records the line ending of the file, LF or CRLF, and the
  write puts it back. A new file is written with LF.
- A file with mixed line endings, or with a lone `\r`, opens read only. The notice counts each kind,
  and the gesture "convert to LF" or "convert to CRLF" converts the document, which becomes editable
  and is written by the ordinary save.
- VS Code, IntelliJ and Zed convert such a file in silence, and the save rewrites lines the person
  did not edit (vscode 1.148.0, `pieceTreeTextBufferBuilder.ts`, `_getEOL`; intellij-community
  `14b343ec`, `LoadTextUtil.java`, `convertLineSeparatorsToSlashN` and `majorLineSeparator`; zed
  v1.29.3, `crates/text/src/text.rs`, `LineEnding`). In Kinein only the gesture changes them. A lone
  `\r` also ends a line in LSP and not in the core.

## File content

The content decides first; the size tier comes after ([editing](editing.md#size-limits)).

```mermaid
flowchart TD
    OPEN["open a file"] --> NUL{"a NUL byte?"}
    NUL -->|yes| BIN["binary: not opened in the editor"]
    NUL -->|no| UTF{"valid UTF-8?"}
    UTF -->|no| RO1["read only<br/>no gesture"]
    UTF -->|yes| EOL{"one line ending,<br/>LF or CRLF?"}
    EOL -->|no| RO2["read only<br/>gesture: convert"]
    EOL -->|yes| SEP{"U+2028 or U+2029?"}
    SEP -->|yes| RO3["read only<br/>gesture: remove them"]
    SEP -->|no| SIZE["size tiers"]
```

- **Read only:** the text is shown, with no highlighting and no LSP, and no edit reaches the file.
  The notice states the reason.
- **UTF-8**, with or without a BOM. The BOM is kept and written back, as VS Code does with
  `utf8bom` (vscode 1.148.0, `src/vs/workbench/services/textfile/common/encoding.ts`).
- **Not valid UTF-8** (a Latin-1 comment in a vendor SDK, a UTF-16 file): read only. The core never
  writes U+FFFD in place of a byte it could not decode. Reopening in another encoding needs its own
  requirement.
- **A NUL byte anywhere** marks the file binary. VS Code looks only at the first 512 bytes
  (`encoding.ts`, above); the core validates every byte anyway.
- **U+2028 and U+2029:** a text component may break a line there while the core, LSP and `rustc` do
  not, which would shift every position after it. The gesture removes them, as VS Code offers by
  default (vscode 1.148.0, `editorOptions.ts`, `unusualLineTerminators`, `prompt`). U+0085 is an
  ordinary character for LSP and the core, and needs no rule.

## Invisible and bidirectional characters

Before trusting a workspace, the person reads its code, and a bidirectional control reorders what
the editor draws while it stays invisible (Trojan Source, CVE-2021-42574). For each version of an
open document, the core reports the position of each character below, and the frontend draws a mark
on it. A setting of the workspace does not turn it off (the maintainer's decision of 2026-11-26).

| Marked | Characters | Source |
| --- | --- | --- |
| Always | `Bidi_Control`: U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069 | Unicode 18.0, `PropList.txt`. VS Code 1.148.0 draws the same 12 (`viewLineRenderer.ts`, `isControlCharacter`) |
| Always | A C0 control other than tab and the line break; DEL; `Default_Ignorable_Code_Point`, except the BOM | Unicode 18.0, `DerivedCoreProperties.txt`. VS Code 1.148.0 marks invisible characters by default (`editorOptions.ts`, `unicodeHighlight.invisibleCharacters`) |
| In the restricted mode | Every character outside U+0020 to U+007E, tab and the line break | VS Code 1.148.0: `unicodeHighlight.nonBasicASCII` defaults to `inUntrustedWorkspace` |

## Invariants

1. Line `i` of the frontend's copy is line `i` of the core's document. The rules on line endings and
   on U+2028 and U+2029 keep it.
2. Opening and saving a file with no edit writes the same bytes (NFR-DUR-03).
3. A position crosses a boundary only with its unit in its type.
4. The frontend converts no unit; it only turns a byte offset into a line and a byte column.

## Acceptance

1. **Round trip:** files with LF, CRLF, a BOM, U+00A0, a character outside the Basic Multilingual
   Plane, a combining mark, tabs and no final line break are opened and saved with no edit, and the
   bytes are equal (NFR-DUR-03).
2. **Property test:** random edits in bytes, with multi-byte characters and line breaks, applied to
   the component and to the core; the texts are equal at every version. A mutant that counts
   characters instead of bytes fails it.
3. **Conversion:** the four prefixes above are a corpus: the scalar columns of `rustc` convert to
   the same position as the byte columns; from the C level, so do the display columns of GCC. A
   mutant with a tab stop of 4 fails it.
4. **Content:** one file per case (NUL, invalid UTF-8, mixed endings, a lone `\r`, U+2028, U+2029,
   a BOM) reaches its state with its notice, and the gesture makes it editable (FR-ED-05).
5. **Marks:** a fixture with each of the 12 `Bidi_Control` characters, a zero width space and a
   non-ASCII letter: each character is marked, the letter only in the restricted mode. A mutant that
   skips U+2066 to U+2069 fails it.
6. **LSP:** rust-analyzer answers `utf-8`; a test server that answers nothing gives the same
   positions in `utf-16`.

## NOT VERIFIED

- The component of P06 while running: what it inserts for Shift+Enter, whether it keeps U+00A0, and
  what it reports for an input method preedit. They enter the measurement of the editor.
- rust-analyzer was read on its branch `master`, not on the tag of the release `2026-11-30`.
- The scalar columns of `rustc` on the four prefixes: computed, not measured.
- GCC's width table for non-ASCII characters; hence the rule that keeps only the line.
- How the frontend draws a mark on a character of zero width.
