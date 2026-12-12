# base

Owner: the files of the crate `kinein-base`, the responsibility and the role of each one, and the
diagrams of each responsibility ([file roles](../architecture/file-roles.md#the-diagrams)). What
the crate holds, its rank and who may use it are in
[building blocks](../architecture/building-blocks.md#the-crates); the criteria it meets, in
[milestone 1](../engineering/definition-of-done.md#milestone-1-the-workspace-and-base).

State on 2026-12-11: the crate holds the causes of an interruption, the ids, the time of the core,
the deadline, the units of a text position and the conversion of a column between them;
`CanonicalPath` enters with step 2
([milestone 1](../engineering/definition-of-done.md#milestone-1-the-workspace-and-base)). The
diagrams below are written by hand: the gate of file roles, which writes the file graph and the
item graphs from the code, enters with the second crate of the core
([what enforces each rule](../architecture/file-roles.md#what-enforces-each-rule)).

## The files

| File | Role | Responsibility | Criticality |
| --- | --- | --- | --- |
| `crates/base/src/lib.rs` | Orchestrator | the public API of base, the vocabulary with no I/O that every crate shares | degraded |
| `crates/base/src/cause.rs` | Specialist | why a request ends without its result, one named cause for each reason | degraded |
| `crates/base/src/clock.rs` | Specialist | the monotonic time of the core: where it is read and how an instant is held | availability, degraded |
| `crates/base/src/column.rs` | Specialist | the conversion of a column between bytes, UTF-16 and scalars, on its line | data, availability, degraded |
| `crates/base/src/deadline.rs` | Specialist | when the time of a request runs out: a deadline at an instant, and its expiry | availability, degraded |
| `crates/base/src/id.rs` | Specialist | the identity of a request, of a job and of a generation, each a type of its own | data, availability |
| `crates/base/src/unit.rs` | Specialist | the units of a text position, each a type of its own | data |

- **`lib.rs`** re-exports `Interruption`, `Clock`, `Instant`, `SteadyClock`, `Deadline`,
  `RequestId`, `JobId`, `Generation`, the five units, `ColumnError` and the four conversions, and
  `FakeClock` only in the tests of base and with the feature `test-support`. It declares six files
  and holds only `mod` and `use` items, so the range of files of an orchestrator does not bind it
  ([file roles](../architecture/file-roles.md#the-three-roles)). It keeps its modules private, and
  a `compile_fail` doctest for each module fails once that module is public: measured on
  2026-12-11 in a copy of the crate, `pub mod cause;` passes Clippy and every test without the
  doctests and fails one with them. The defects that build and pass the tests change only names:
  measured on 2026-12-11 in a copy of the crate, `JobId as RequestId, RequestId as JobId` passes
  the build, Clippy and every test, and so do `LineIndex as ByteOffset, ByteOffset as LineIndex`
  and a second name such as `JobId as Job`, since the types stay distinct, and only a name is
  wrong. Measured on 2026-12-11
  in a copy of the crate, a re-export dropped fails: `SteadyClock`, `Deadline`, `LineIndex`,
  `ByteOffset` or a conversion fails the build, since the item left without a use is dead code and
  `build.warnings = "deny"` stops it; `Instant`, `Clock`, `ByteColumn`, `Utf16Column`,
  `ScalarColumn` or `ColumnError` fails a doctest, and `FakeClock` the unit tests of
  `deadline.rs`, with E0432; `Instant` and `Deadline` swapped fail a doctest with E0308, and so do
  `ByteColumn` and `Utf16Column`, and `byte_to_utf16` and `utf16_to_byte`. A wrong name misleads
  and loses nothing, hence `degraded`.
- **`cause.rs`** holds `Interruption`, with `DeadlineExceeded` and `RequestCancelled`: two causes,
  neither of them "stale" (E7 of [execution](../architecture/execution.md#invariants);
  [FM-19](../risks/failure-modes.md)). A wrong cause misleads the person and loses nothing, hence
  `degraded`.
- **`clock.rs`** holds the `Clock` port, `Send + Sync`; `Instant`, a count of nanoseconds from one
  origin per process that only this file builds; `SteadyClock`, the clock of the product; and
  `FakeClock`, the test double, behind `cfg(any(test, feature = "test-support"))`. Why the time is
  an instant of base, and how the double stays out of the product, is in
  [ports and adapters](../architecture/building-blocks.md#ports-and-adapters). A clock that stops
  never expires a deadline, so a hung tool keeps its job (E2), and a panic in it ends the core (E5),
  hence `availability`; a clock that runs fast ends a request early with `DeadlineExceeded`, hence
  `degraded`.
- **`column.rs`** holds `ColumnError` and the conversion of a column between bytes and UTF-16
  code units and between bytes and scalar values, in both directions (M1-6). A conversion walks
  its line from the start to the column, and the first `\n` ends the line, so its cost is at most
  the length of the line. A column inside a character or past the end of its line is
  `InsideCharacter` or `PastEndOfLine`, never a panic and never a rounded column (M1-7). The tests
  run on the four prefixes of the
  [measured table](../architecture/text-and-positions.md#the-unit-of-each-component), at each edge
  of their characters and past the end of each line. Measured on 2026-12-11 in a copy of the
  crate: counting bytes as UTF-16, or rounding a column inside a character to the next one, fails
  the tests. A wrong column puts the edit of a language server on the wrong bytes of the text,
  hence `data`; a column comes as a tool reported it, and a panic in it ends the core (E5), hence
  `availability`; a diagnostic at a wrong column misleads and loses nothing, hence `degraded`.
- **`deadline.rs`** holds `Deadline`, which expires exactly at its instant, read through the
  `Clock` port: its tests run with the `FakeClock` one tick before, at and after the instant, and
  never sleep (M1-9; E10). A deadline that never expires leaves a hung tool on its job, hence
  `availability`; one that expires early ends a request before its time, hence `degraded`.
- **`id.rs`** holds `RequestId`, `JobId` and `Generation`. A `Generation` starts at `FIRST` and
  moves only to its successor, so the result of an older generation is told apart and never
  applied (E6; [FM-10](../risks/failure-modes.md)). A defect there applies a stale result to the
  text of a document, hence `data`; the successor of the last generation panics and ends the core
  (E5), hence `availability`. The form of a request id on the wire is decided with the
  contract (P04); `RequestId` is the id inside the core.
- **`unit.rs`** holds `LineIndex`, `ByteOffset`, `ByteColumn`, `Utf16Column` and `ScalarColumn`,
  each a type of its own (M1-5); the meaning and the origin of each are in the
  [glossary](../glossary.md#text-and-positions). A `ScalarColumn` is built from a `NonZeroUsize`,
  so none is 0. Each pair of units is tried once by a `compile_fail` doctest whose twin compiles.
  A UTF-16 column taken as a byte column puts the edit of a language server on the wrong bytes of
  the text, hence `data`.

## The file graph

```mermaid
flowchart TD
    lib["crates/base/src/lib.rs<br/>the public API of base, the vocabulary with no I/O that every crate shares<br/>degraded"]
    cause["crates/base/src/cause.rs<br/>why a request ends without its result, one named cause for each reason<br/>degraded"]
    clock["crates/base/src/clock.rs<br/>the monotonic time of the core: where it is read and how an instant is held<br/>availability, degraded"]
    deadline["crates/base/src/deadline.rs<br/>when the time of a request runs out: a deadline at an instant, and its expiry<br/>availability, degraded"]
    id["crates/base/src/id.rs<br/>the identity of a request, of a job and of a generation, each a type of its own<br/>data, availability"]
    column["crates/base/src/column.rs<br/>the conversion of a column between bytes, UTF-16 and scalars, on its line<br/>data, availability, degraded"]
    unit["crates/base/src/unit.rs<br/>the units of a text position, each a type of its own<br/>data"]
    lib --> cause
    lib --> clock
    lib --> column
    lib --> deadline
    lib --> id
    lib --> unit
    column --> unit
    deadline --> clock
```

## The flow of lib.rs

`lib.rs` holds only `mod` declarations and re-exports, so it has no flow
([file roles](../architecture/file-roles.md#the-diagrams)); the file graph above shows the files
it uses.

## The item graph of cause.rs

```mermaid
flowchart LR
    interruption["Interruption"]
    display["impl Display for Interruption"]
    error["impl Error for Interruption"]
    display --> interruption
    error --> interruption
```

## The item graph of clock.rs

```mermaid
flowchart LR
    instant["Instant"]
    checked_add["Instant::checked_add"]
    clock["Clock"]
    steady["SteadyClock"]
    origin["ORIGIN"]
    steady_now["impl Clock for SteadyClock"]
    fake["FakeClock"]
    fake_new["FakeClock::new"]
    advance["FakeClock::advance"]
    fake_default["impl Default for FakeClock"]
    fake_now["impl Clock for FakeClock"]
    checked_add --> instant
    clock --> instant
    steady_now --> clock
    steady_now --> steady
    steady_now --> origin
    steady_now --> instant
    fake --> instant
    fake_new --> fake
    fake_new --> instant
    advance --> fake
    advance --> checked_add
    fake_default --> fake
    fake_default --> fake_new
    fake_now --> clock
    fake_now --> fake
    fake_now --> instant
```

## The item graph of column.rs

```mermaid
flowchart LR
    error["ColumnError"]
    display["impl Display for ColumnError"]
    error_impl["impl Error for ColumnError"]
    byte_to_utf16["byte_to_utf16"]
    utf16_to_byte["utf16_to_byte"]
    byte_to_scalar["byte_to_scalar"]
    scalar_to_byte["scalar_to_byte"]
    walk["walk"]
    one_scalar["one_scalar"]
    display --> error
    error_impl --> error
    byte_to_utf16 --> walk
    byte_to_utf16 --> error
    utf16_to_byte --> walk
    utf16_to_byte --> error
    byte_to_scalar --> walk
    byte_to_scalar --> one_scalar
    byte_to_scalar --> error
    scalar_to_byte --> walk
    scalar_to_byte --> one_scalar
    scalar_to_byte --> error
    walk --> error
```

## The item graph of deadline.rs

```mermaid
flowchart LR
    deadline["Deadline"]
    at["Deadline::at"]
    is_expired["Deadline::is_expired"]
    at --> deadline
    is_expired --> deadline
```

## The item graph of id.rs

```mermaid
flowchart LR
    request["RequestId"]
    request_new["RequestId::new"]
    job["JobId"]
    job_new["JobId::new"]
    generation["Generation"]
    first["Generation::FIRST"]
    next["Generation::next"]
    request_new --> request
    job_new --> job
    first --> generation
    next --> generation
```

## The item graph of unit.rs

```mermaid
flowchart LR
    line["LineIndex"]
    line_new["LineIndex::new"]
    offset["ByteOffset"]
    offset_new["ByteOffset::new"]
    byte["ByteColumn"]
    byte_new["ByteColumn::new"]
    utf16["Utf16Column"]
    utf16_new["Utf16Column::new"]
    scalar["ScalarColumn"]
    scalar_new["ScalarColumn::new"]
    line_new --> line
    offset_new --> offset
    byte_new --> byte
    utf16_new --> utf16
    scalar_new --> scalar
```

## NOT VERIFIED

- That the gate of file roles, when it is written, generates these graphs as written here.
