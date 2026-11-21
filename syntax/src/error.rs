use std::error::Error;
use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;

/// A structured parse error with a source excerpt for display.
#[derive(Clone, PartialEq, Eq)]
pub struct ParseError {
    offset: usize,
    line: usize,
    column: usize,
    source: String,
    source_truncated_right: bool,
    message: String,
}

impl ParseError {
    pub(crate) fn new(input: &str, offset: usize, message: impl Into<String>) -> Self {
        let (line, column, source, source_truncated_right) = locate(input, offset);
        Self { offset, line, column, source, source_truncated_right, message: message.into() }
    }

    /// Byte offset in the source where parsing failed.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// One-based line number of the failure.
    pub fn line(&self) -> usize {
        self.line
    }

    /// One-based character column of the failure.
    pub fn column(&self) -> usize {
        self.column
    }

    /// The error line, limited to at most 64 characters on either side.
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

fn locate(input: &str, offset: usize) -> (usize, usize, String, bool) {
    let offset = offset.min(input.len());
    debug_assert!(input.is_char_boundary(offset), "offset must be a char boundary");
    let before = &input[.. offset];
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let line_end = input[offset ..].find('\n').map_or(input.len(), |index| offset + index);
    let content_end = if line_end > line_start && input.as_bytes()[line_end - 1] == b'\r' {
        line_end - 1
    } else {
        line_end
    };
    let line_text = &input[line_start .. content_end];
    let error_in_line = offset.min(content_end);
    let column = input[line_start .. error_in_line].chars().count() + 1;
    let line_len = line_text.chars().count();
    let error_index = column - 1;
    let start = error_index.saturating_sub(64);
    let end = (error_index + 65).min(line_len);
    let source = line_text.chars().skip(start).take(end - start).collect();
    let source_truncated_right = end < line_len;
    (line, column, source, source_truncated_right)
}

impl Debug for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let error_index = self.column.saturating_sub(1);
        let source_start = error_index.saturating_sub(64);
        let left_truncated = source_start > 0;
        let left_marker = if left_truncated { "..." } else { "" };
        let right_marker = if self.source_truncated_right { "..." } else { "" };
        let caret_padding = self
            .source
            .chars()
            .take(error_index - source_start)
            .map(|c| if c == '\t' { 4 } else { 1 })
            .sum::<usize>()
            + left_marker.len();
        let source = self.source.replace('\t', "    ");

        writeln!(f, "parse error: {}", self.message)?;
        writeln!(f, "  --> line {}, column {}", self.line, self.column)?;
        let number_width = self.line.to_string().len();
        let gutter_width = number_width + 1;
        writeln!(f, "{:>gutter_width$} |", "")?;
        writeln!(f, " {:>number_width$} | {left_marker}{source}{right_marker}", self.line)?;
        write!(f, "{:>gutter_width$} | {}^", "", " ".repeat(caret_padding))
    }
}

impl Error for ParseError {}
