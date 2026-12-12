//! Responsibility: the units of a text position, each a type of its own.
//!
//! Role: specialist
//! Commanded by: crates/base/src/lib.rs
//! Criticality: data
//! Documented in: docs/crates/base.md, section "The files"
//!
//! The core counts in UTF-8 bytes, and every other unit exists only at the boundary with a tool
//! (docs/architecture/text-and-positions.md, section "Inside the core"). A position carries its
//! unit in its type and never crosses a crate as a bare integer (docs/engineering/code-standard.md,
//! section "Rules only review catches"). A UTF-16 column taken as a byte column puts the edit of a
//! language server on the wrong bytes of the text, hence the level `data`.
//!
//! Each pair of units is tried once, in the documentation of the first of the two in the order of
//! this file, by a `compile_fail` doctest whose twin compiles once the mistake is removed
//! (docs/engineering/definition-of-done.md, M1-5).

use std::num::NonZeroUsize;

/// A line of a document, from 0, ended by `\n` (docs/glossary.md, "line").
///
/// A `LineIndex` passes where one is expected:
///
/// ```
/// use kinein_base::LineIndex;
/// fn go_to(_: LineIndex) {}
/// go_to(LineIndex::new(3));
/// ```
///
/// A `ByteOffset` does not:
///
/// ```compile_fail,E0308
/// use kinein_base::{ByteOffset, LineIndex};
/// fn go_to(_: LineIndex) {}
/// go_to(ByteOffset::new(3));
/// ```
///
/// Nor a `ByteColumn`:
///
/// ```compile_fail,E0308
/// use kinein_base::{ByteColumn, LineIndex};
/// fn go_to(_: LineIndex) {}
/// go_to(ByteColumn::new(3));
/// ```
///
/// Nor a `Utf16Column`:
///
/// ```compile_fail,E0308
/// use kinein_base::{LineIndex, Utf16Column};
/// fn go_to(_: LineIndex) {}
/// go_to(Utf16Column::new(3));
/// ```
///
/// Nor a `ScalarColumn`:
///
/// ```compile_fail,E0308
/// use std::num::NonZeroUsize;
/// use kinein_base::{LineIndex, ScalarColumn};
/// fn go_to(_: LineIndex) {}
/// go_to(ScalarColumn::new(NonZeroUsize::MIN));
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::LineIndex;
/// fn go_to(_: LineIndex) {}
/// go_to(3_usize);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineIndex(usize);

impl LineIndex {
    /// The line numbered `number`, from 0.
    #[must_use]
    pub const fn new(number: usize) -> Self {
        Self(number)
    }
}

/// A position in UTF-8 bytes from the start of a document, the unit inside the core
/// (docs/glossary.md, "byte offset").
///
/// A `ByteOffset` passes where one is expected:
///
/// ```
/// use kinein_base::ByteOffset;
/// fn insert_at(_: ByteOffset) {}
/// insert_at(ByteOffset::new(3));
/// ```
///
/// A `ByteColumn` does not:
///
/// ```compile_fail,E0308
/// use kinein_base::{ByteColumn, ByteOffset};
/// fn insert_at(_: ByteOffset) {}
/// insert_at(ByteColumn::new(3));
/// ```
///
/// Nor a `Utf16Column`:
///
/// ```compile_fail,E0308
/// use kinein_base::{ByteOffset, Utf16Column};
/// fn insert_at(_: ByteOffset) {}
/// insert_at(Utf16Column::new(3));
/// ```
///
/// Nor a `ScalarColumn`:
///
/// ```compile_fail,E0308
/// use std::num::NonZeroUsize;
/// use kinein_base::{ByteOffset, ScalarColumn};
/// fn insert_at(_: ByteOffset) {}
/// insert_at(ScalarColumn::new(NonZeroUsize::MIN));
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::ByteOffset;
/// fn insert_at(_: ByteOffset) {}
/// insert_at(3_usize);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteOffset(usize);

impl ByteOffset {
    /// The offset of `count` bytes from the start of the document.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self(count)
    }
}

/// A column in UTF-8 bytes from the start of a line, from 0, the unit between the UI and the core
/// (docs/glossary.md, "byte column").
///
/// A `ByteColumn` passes where one is expected:
///
/// ```
/// use kinein_base::ByteColumn;
/// fn place(_: ByteColumn) {}
/// place(ByteColumn::new(3));
/// ```
///
/// A `Utf16Column` does not:
///
/// ```compile_fail,E0308
/// use kinein_base::{ByteColumn, Utf16Column};
/// fn place(_: ByteColumn) {}
/// place(Utf16Column::new(3));
/// ```
///
/// Nor a `ScalarColumn`:
///
/// ```compile_fail,E0308
/// use std::num::NonZeroUsize;
/// use kinein_base::{ByteColumn, ScalarColumn};
/// fn place(_: ByteColumn) {}
/// place(ScalarColumn::new(NonZeroUsize::MIN));
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::ByteColumn;
/// fn place(_: ByteColumn) {}
/// place(3_usize);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteColumn(pub(crate) usize);

impl ByteColumn {
    /// The column after `count` bytes of its line.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self(count)
    }
}

/// A column in UTF-16 code units, from 0, the unit of a language server that negotiates only
/// `utf-16` (docs/glossary.md, "UTF-16 column").
///
/// A `Utf16Column` passes where one is expected:
///
/// ```
/// use kinein_base::Utf16Column;
/// fn report(_: Utf16Column) {}
/// report(Utf16Column::new(3));
/// ```
///
/// A `ScalarColumn` does not:
///
/// ```compile_fail,E0308
/// use std::num::NonZeroUsize;
/// use kinein_base::{ScalarColumn, Utf16Column};
/// fn report(_: Utf16Column) {}
/// report(ScalarColumn::new(NonZeroUsize::MIN));
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::Utf16Column;
/// fn report(_: Utf16Column) {}
/// report(3_usize);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Utf16Column(pub(crate) usize);

impl Utf16Column {
    /// The column after `count` UTF-16 code units of its line.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self(count)
    }
}

/// A column in Unicode scalar values, from 1, as `rustc` reports it in its JSON diagnostics
/// (docs/glossary.md, "scalar column").
///
/// The constructor takes a `NonZeroUsize`, so no `ScalarColumn` is 0: a tool that reports 0 is
/// refused where its output is read.
///
/// A `ScalarColumn` passes where one is expected:
///
/// ```
/// use std::num::NonZeroUsize;
/// use kinein_base::ScalarColumn;
/// fn report(_: ScalarColumn) {}
/// report(ScalarColumn::new(NonZeroUsize::MIN));
/// ```
///
/// A bare integer does not:
///
/// ```compile_fail,E0308
/// use kinein_base::ScalarColumn;
/// fn report(_: ScalarColumn) {}
/// report(1_usize);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScalarColumn(pub(crate) NonZeroUsize);

impl ScalarColumn {
    /// The column numbered `number`, from 1.
    #[must_use]
    pub const fn new(number: NonZeroUsize) -> Self {
        Self(number)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use super::{ByteColumn, ByteOffset, LineIndex, ScalarColumn, Utf16Column};

    #[test]
    fn positions_of_the_same_count_are_equal_and_of_different_counts_are_not() {
        assert_eq!(LineIndex::new(3), LineIndex::new(3));
        assert_ne!(LineIndex::new(3), LineIndex::new(4));
        assert_eq!(ByteOffset::new(3), ByteOffset::new(3));
        assert_ne!(ByteOffset::new(3), ByteOffset::new(4));
        assert_eq!(ByteColumn::new(3), ByteColumn::new(3));
        assert_ne!(ByteColumn::new(3), ByteColumn::new(4));
        assert_eq!(Utf16Column::new(3), Utf16Column::new(3));
        assert_ne!(Utf16Column::new(3), Utf16Column::new(4));
        let third = NonZeroUsize::new(3).unwrap();
        let fourth = NonZeroUsize::new(4).unwrap();
        assert_eq!(ScalarColumn::new(third), ScalarColumn::new(third));
        assert_ne!(ScalarColumn::new(third), ScalarColumn::new(fourth));
    }

    #[test]
    fn a_later_position_compares_greater() {
        assert!(LineIndex::new(4) > LineIndex::new(3));
        assert!(ByteOffset::new(4) > ByteOffset::new(3));
        assert!(ByteColumn::new(4) > ByteColumn::new(3));
        assert!(Utf16Column::new(4) > Utf16Column::new(3));
        let third = NonZeroUsize::new(3).unwrap();
        let fourth = NonZeroUsize::new(4).unwrap();
        assert!(ScalarColumn::new(fourth) > ScalarColumn::new(third));
    }
}
