//! Responsibility: the conversion of a column between bytes, UTF-16 and scalars, on its line.
//!
//! Role: specialist
//! Commanded by: crates/base/src/lib.rs
//! Criticality: data, availability, degraded
//! Documented in: docs/crates/base.md, section "The files"
//!
//! A conversion walks one line from its start to the column, so its cost is the length of the
//! line, never of the text (docs/architecture/text-and-positions.md, section "Inside the core"). A
//! column inside a character or past the end of its line is a named error, never a panic and never
//! a rounded column (docs/engineering/definition-of-done.md, M1-6 and M1-7). A wrong column puts
//! the edit of a language server on the wrong bytes of the text, hence `data`. A column comes here
//! as a tool reported it, and a panic ends the core (docs/architecture/execution.md, section
//! "Invariants", E5), hence `availability`. A diagnostic at a wrong column misleads and loses
//! nothing, hence `degraded`.

use std::cmp::Ordering;
use std::error::Error;
use std::fmt;
use std::num::NonZeroUsize;

use crate::unit::{ByteColumn, ScalarColumn, Utf16Column};

/// Why a column does not convert on its line.
///
/// The type is not `#[non_exhaustive]`, so a caller matches each cause by name, as with
/// `Interruption`.
///
/// A column inside the 4 bytes of U+1F600 is one cause, and a column past the end of the line the
/// other:
///
/// ```
/// use kinein_base::{ByteColumn, ColumnError, byte_to_utf16};
/// let line = "/*\u{1F600}*/";
/// let inside = byte_to_utf16(line, ByteColumn::new(3));
/// assert_eq!(inside, Err(ColumnError::InsideCharacter));
/// let past = byte_to_utf16(line, ByteColumn::new(9));
/// assert_eq!(past, Err(ColumnError::PastEndOfLine));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColumnError {
    /// The column falls between the code units of one character.
    InsideCharacter,
    /// The column is past the end of its line: past its last character, or past its `\n`.
    PastEndOfLine,
}

impl fmt::Display for ColumnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsideCharacter => f.pad("the column falls inside a character"),
            Self::PastEndOfLine => f.pad("the column is past the end of its line"),
        }
    }
}

impl Error for ColumnError {}

/// The UTF-16 column at `column` of `line`.
///
/// `line` is the text of one line; the walk ends at its first `\n`, the end of a line in the core.
///
/// U+1F600 takes 4 bytes and 2 UTF-16 code units:
///
/// ```
/// use kinein_base::{ByteColumn, Utf16Column, byte_to_utf16};
/// let line = "/*\u{1F600}*/ x";
/// assert_eq!(byte_to_utf16(line, ByteColumn::new(9)), Ok(Utf16Column::new(7)));
/// ```
///
/// # Errors
///
/// [`ColumnError::InsideCharacter`] when `column` falls inside the bytes of one character, and
/// [`ColumnError::PastEndOfLine`] when it is past the end of the line.
pub fn byte_to_utf16(line: &str, column: ByteColumn) -> Result<Utf16Column, ColumnError> {
    walk(line, column.0, char::len_utf8, char::len_utf16).map(Utf16Column)
}

/// The byte column at `column` of `line`.
///
/// `line` is the text of one line; the walk ends at its first `\n`, the end of a line in the core.
///
/// U+1F600 takes 2 UTF-16 code units and 4 bytes:
///
/// ```
/// use kinein_base::{ByteColumn, Utf16Column, utf16_to_byte};
/// let line = "/*\u{1F600}*/ x";
/// assert_eq!(utf16_to_byte(line, Utf16Column::new(7)), Ok(ByteColumn::new(9)));
/// ```
///
/// # Errors
///
/// [`ColumnError::InsideCharacter`] when `column` falls between the two code units of one
/// character, and [`ColumnError::PastEndOfLine`] when it is past the end of the line.
pub fn utf16_to_byte(line: &str, column: Utf16Column) -> Result<ByteColumn, ColumnError> {
    walk(line, column.0, char::len_utf16, char::len_utf8).map(ByteColumn)
}

/// The scalar column at `column` of `line`.
///
/// `line` is the text of one line; the walk ends at its first `\n`, the end of a line in the core.
///
/// U+1F600 takes 4 bytes and is one scalar value, and a scalar column counts from 1:
///
/// ```
/// use std::num::NonZeroUsize;
/// use kinein_base::{ByteColumn, ScalarColumn, byte_to_scalar};
/// let line = "/*\u{1F600}*/ x";
/// let column = ScalarColumn::new(NonZeroUsize::new(7).unwrap());
/// assert_eq!(byte_to_scalar(line, ByteColumn::new(9)), Ok(column));
/// ```
///
/// # Errors
///
/// [`ColumnError::InsideCharacter`] when `column` falls inside the bytes of one character, and
/// [`ColumnError::PastEndOfLine`] when it is past the end of the line.
pub fn byte_to_scalar(line: &str, column: ByteColumn) -> Result<ScalarColumn, ColumnError> {
    let before = walk(line, column.0, char::len_utf8, one_scalar)?;
    // The count is at most the length of the line, and the size of a slice is at most isize::MAX
    // (core::slice::from_raw_parts, "Safety"), so the sum never saturates.
    Ok(ScalarColumn(NonZeroUsize::MIN.saturating_add(before)))
}

/// The byte column at `column` of `line`.
///
/// `line` is the text of one line; the walk ends at its first `\n`, the end of a line in the core.
///
/// U+1F600 is one scalar value and takes 4 bytes, and a scalar column counts from 1:
///
/// ```
/// use std::num::NonZeroUsize;
/// use kinein_base::{ByteColumn, ScalarColumn, scalar_to_byte};
/// let line = "/*\u{1F600}*/ x";
/// let column = ScalarColumn::new(NonZeroUsize::new(7).unwrap());
/// assert_eq!(scalar_to_byte(line, column), Ok(ByteColumn::new(9)));
/// ```
///
/// # Errors
///
/// [`ColumnError::PastEndOfLine`] when `column` is past the end of the line. A scalar column never
/// falls inside a character, since each character is one scalar value.
pub fn scalar_to_byte(line: &str, column: ScalarColumn) -> Result<ByteColumn, ColumnError> {
    // The column counts from 1, so the scalar values before it are one fewer; the type keeps the
    // column above 0.
    let before = column.0.get() - 1;
    walk(line, before, one_scalar, char::len_utf8).map(ByteColumn)
}

/// The count of `output` units on `line` before the point where its `source` units reach
/// `target`.
///
/// The walk ends at `target` or at the first `\n`: the document of the core holds `\n` only, and
/// it ends a line (docs/architecture/text-and-positions.md, section "Line endings").
fn walk(
    line: &str,
    target: usize,
    source: fn(char) -> usize,
    output: fn(char) -> usize,
) -> Result<usize, ColumnError> {
    let mut walked = 0;
    let mut counted = 0;
    for character in line.chars() {
        if walked >= target {
            break;
        }
        if character == '\n' {
            return Err(ColumnError::PastEndOfLine);
        }
        // Neither count passes the bytes walked, at most the length of the line, so neither
        // overflows.
        walked += source(character);
        counted += output(character);
    }
    match walked.cmp(&target) {
        Ordering::Equal => Ok(counted),
        Ordering::Greater => Err(ColumnError::InsideCharacter),
        Ordering::Less => Err(ColumnError::PastEndOfLine),
    }
}

/// The scalar values of `character`: one, since "A `char` is a 'Unicode scalar value'" (std,
/// primitive `char`).
const fn one_scalar(_character: char) -> usize {
    1
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use super::{ColumnError, byte_to_scalar, byte_to_utf16, scalar_to_byte, utf16_to_byte};
    use crate::unit::{ByteColumn, ScalarColumn, Utf16Column};

    /// The four prefixes of the measured table, each with the column of what follows it in bytes,
    /// in UTF-16 code units and in scalar values, all from 1 as the table gives them
    /// (docs/architecture/text-and-positions.md, section "The unit of each component").
    const PREFIXES: [(&str, usize, usize, usize); 4] = [
        ("/*\u{4E2D}*/ int a = ", 17, 15, 15),
        ("/*\u{1F600}*/ int b = ", 18, 16, 15),
        ("\tint c = ", 10, 10, 10),
        ("/*\u{E9}*/ int d = ", 16, 15, 15),
    ];

    fn scalar(number: usize) -> ScalarColumn {
        ScalarColumn::new(NonZeroUsize::new(number).unwrap())
    }

    #[test]
    fn the_table_gives_the_byte_column_after_each_prefix() {
        for (prefix, byte, _, _) in PREFIXES {
            assert_eq!(prefix.len() + 1, byte, "prefix {prefix:?}");
        }
    }

    #[test]
    fn the_four_prefixes_convert_from_bytes_to_the_measured_columns() {
        for (prefix, byte, utf16, scalar_number) in PREFIXES {
            let line = format!("{prefix}x;");
            // A byte column and a UTF-16 column count from 0, the table from 1.
            let column = ByteColumn::new(byte - 1);
            assert_eq!(
                byte_to_utf16(&line, column),
                Ok(Utf16Column::new(utf16 - 1)),
                "prefix {prefix:?}"
            );
            assert_eq!(
                byte_to_scalar(&line, column),
                Ok(scalar(scalar_number)),
                "prefix {prefix:?}"
            );
        }
    }

    #[test]
    fn the_four_prefixes_convert_from_the_measured_columns_to_bytes() {
        for (prefix, byte, utf16, scalar_number) in PREFIXES {
            let line = format!("{prefix}x;");
            let column = ByteColumn::new(byte - 1);
            assert_eq!(
                utf16_to_byte(&line, Utf16Column::new(utf16 - 1)),
                Ok(column),
                "prefix {prefix:?}"
            );
            assert_eq!(
                scalar_to_byte(&line, scalar(scalar_number)),
                Ok(column),
                "prefix {prefix:?}"
            );
        }
    }

    #[test]
    fn a_byte_column_inside_a_character_is_an_error() {
        let cases = [
            ("after the first byte of U+4E2D", "/*\u{4E2D}*/", 3),
            ("after the second byte of U+4E2D", "/*\u{4E2D}*/", 4),
            ("after the first byte of U+1F600", "/*\u{1F600}*/", 3),
            ("after the second byte of U+1F600", "/*\u{1F600}*/", 4),
            ("after the third byte of U+1F600", "/*\u{1F600}*/", 5),
            ("after the first byte of U+00E9", "/*\u{E9}*/", 3),
        ];
        for (name, line, byte) in cases {
            let column = ByteColumn::new(byte);
            assert_eq!(
                byte_to_utf16(line, column),
                Err(ColumnError::InsideCharacter),
                "case: {name}"
            );
            assert_eq!(
                byte_to_scalar(line, column),
                Err(ColumnError::InsideCharacter),
                "case: {name}"
            );
        }
    }

    #[test]
    fn a_byte_column_at_each_edge_of_a_character_converts() {
        let cases = [
            ("before U+4E2D", "/*\u{4E2D}*/", 2, 2, 3),
            ("after U+4E2D", "/*\u{4E2D}*/", 5, 3, 4),
            ("before U+1F600", "/*\u{1F600}*/", 2, 2, 3),
            ("after U+1F600", "/*\u{1F600}*/", 6, 4, 4),
            ("before the tab", "\tint c = ", 0, 0, 1),
            ("after the tab", "\tint c = ", 1, 1, 2),
            ("before U+00E9", "/*\u{E9}*/", 2, 2, 3),
            ("after U+00E9", "/*\u{E9}*/", 4, 3, 4),
        ];
        for (name, line, byte, utf16, scalar_number) in cases {
            let column = ByteColumn::new(byte);
            assert_eq!(
                byte_to_utf16(line, column),
                Ok(Utf16Column::new(utf16)),
                "case: {name}"
            );
            assert_eq!(
                byte_to_scalar(line, column),
                Ok(scalar(scalar_number)),
                "case: {name}"
            );
            assert_eq!(
                utf16_to_byte(line, Utf16Column::new(utf16)),
                Ok(column),
                "case: {name}"
            );
            assert_eq!(
                scalar_to_byte(line, scalar(scalar_number)),
                Ok(column),
                "case: {name}"
            );
        }
    }

    #[test]
    fn a_utf16_column_between_the_two_units_of_a_character_is_an_error() {
        assert_eq!(
            utf16_to_byte("/*\u{1F600}*/", Utf16Column::new(3)),
            Err(ColumnError::InsideCharacter)
        );
    }

    #[test]
    fn a_column_past_the_end_of_the_line_is_an_error() {
        for (prefix, _, _, _) in PREFIXES {
            let line = format!("{prefix}x;");
            let bytes = line.len();
            let units = line.encode_utf16().count();
            let scalars = line.chars().count();
            assert_eq!(
                byte_to_utf16(&line, ByteColumn::new(bytes)),
                Ok(Utf16Column::new(units)),
                "end of {line:?}"
            );
            assert_eq!(
                byte_to_utf16(&line, ByteColumn::new(bytes + 1)),
                Err(ColumnError::PastEndOfLine),
                "past {line:?}"
            );
            assert_eq!(
                byte_to_scalar(&line, ByteColumn::new(bytes + 1)),
                Err(ColumnError::PastEndOfLine),
                "past {line:?}"
            );
            assert_eq!(
                utf16_to_byte(&line, Utf16Column::new(units)),
                Ok(ByteColumn::new(bytes)),
                "end of {line:?}"
            );
            assert_eq!(
                utf16_to_byte(&line, Utf16Column::new(units + 1)),
                Err(ColumnError::PastEndOfLine),
                "past {line:?}"
            );
            assert_eq!(
                scalar_to_byte(&line, scalar(scalars + 1)),
                Ok(ByteColumn::new(bytes)),
                "end of {line:?}"
            );
            assert_eq!(
                scalar_to_byte(&line, scalar(scalars + 2)),
                Err(ColumnError::PastEndOfLine),
                "past {line:?}"
            );
        }
    }

    #[test]
    fn the_largest_column_is_past_the_end_and_not_a_panic() {
        let line = "/*\u{1F600}*/";
        assert_eq!(
            byte_to_utf16(line, ByteColumn::new(usize::MAX)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(
            byte_to_scalar(line, ByteColumn::new(usize::MAX)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(
            utf16_to_byte(line, Utf16Column::new(usize::MAX)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(
            scalar_to_byte(line, ScalarColumn::new(NonZeroUsize::MAX)),
            Err(ColumnError::PastEndOfLine)
        );
    }

    #[test]
    fn a_line_ends_at_its_first_line_feed() {
        let text = "ab\ncd";
        assert_eq!(
            byte_to_utf16(text, ByteColumn::new(2)),
            Ok(Utf16Column::new(2))
        );
        assert_eq!(
            byte_to_utf16(text, ByteColumn::new(3)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(
            byte_to_scalar(text, ByteColumn::new(4)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(
            utf16_to_byte(text, Utf16Column::new(3)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(scalar_to_byte(text, scalar(3)), Ok(ByteColumn::new(2)));
        assert_eq!(
            scalar_to_byte(text, scalar(4)),
            Err(ColumnError::PastEndOfLine)
        );
    }

    #[test]
    fn a_column_inside_a_character_after_the_line_feed_is_past_the_end() {
        assert_eq!(
            byte_to_utf16("a\n\u{4E2D}", ByteColumn::new(3)),
            Err(ColumnError::PastEndOfLine)
        );
    }

    #[test]
    fn an_empty_line_has_one_column() {
        assert_eq!(
            byte_to_utf16("", ByteColumn::new(0)),
            Ok(Utf16Column::new(0))
        );
        assert_eq!(byte_to_scalar("", ByteColumn::new(0)), Ok(scalar(1)));
        assert_eq!(
            utf16_to_byte("", Utf16Column::new(0)),
            Ok(ByteColumn::new(0))
        );
        assert_eq!(scalar_to_byte("", scalar(1)), Ok(ByteColumn::new(0)));
        assert_eq!(
            byte_to_utf16("", ByteColumn::new(1)),
            Err(ColumnError::PastEndOfLine)
        );
        assert_eq!(
            scalar_to_byte("", scalar(2)),
            Err(ColumnError::PastEndOfLine)
        );
    }

    #[test]
    fn every_boundary_of_the_four_lines_converts_and_comes_back() {
        for (prefix, _, _, _) in PREFIXES {
            let line = format!("{prefix}x;");
            let ends = line.char_indices().map(|(start, _)| start);
            for byte in ends.chain([line.len()]) {
                let column = ByteColumn::new(byte);
                let utf16 = byte_to_utf16(&line, column).unwrap();
                assert_eq!(
                    utf16_to_byte(&line, utf16),
                    Ok(column),
                    "{line:?} at {byte}"
                );
                let scalar_column = byte_to_scalar(&line, column).unwrap();
                assert_eq!(
                    scalar_to_byte(&line, scalar_column),
                    Ok(column),
                    "{line:?} at {byte}"
                );
            }
        }
    }

    #[test]
    fn each_error_has_a_text_of_its_own() {
        let inside = ColumnError::InsideCharacter.to_string();
        let past = ColumnError::PastEndOfLine.to_string();
        assert!(inside.contains("inside"), "InsideCharacter reads: {inside}");
        assert!(past.contains("past the end"), "PastEndOfLine reads: {past}");
    }

    #[test]
    fn the_text_of_an_error_takes_the_width_and_the_alignment() {
        for error in [ColumnError::InsideCharacter, ColumnError::PastEndOfLine] {
            let text = error.to_string();
            assert_eq!(
                format!("{error:>width$}", width = text.len() + 3),
                format!("   {text}")
            );
        }
    }
}
