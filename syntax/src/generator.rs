use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Write;

use bigdecimal::BigDecimal;

use crate::type_::Bit;
use crate::type_::Decimal;
use crate::type_::Int;
use crate::type_::KeyValue;
use crate::type_::List;
use crate::type_::Map;
use crate::type_::Text;
use crate::type_::Tree;

/// Formatting options.
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct FmtOptions {
    /// Deterministic, single-line output.
    pub compact: bool,
    /// Explicit prefixes and quotes instead of shorthands.
    pub normalized: bool,
    /// Multi-line containers and text.
    pub pretty: bool,
}

impl<'a> From<&Formatter<'a>> for FmtOptions {
    fn from(f: &Formatter<'a>) -> Self {
        Self { pretty: f.alternate(), ..Default::default() }
    }
}

/// The type of a formatted value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ReprType {
    Bit,
    Int,
    Decimal,
    Text,
    LeanText,
    List,
    Tuple,
    Map,
    Tree,
    KeyValue,
    Other,
}

/// A value that can be formatted as Air syntax.
pub trait FmtRepr {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result;

    fn get_type(&self) -> ReprType;

    /// True for the empty bit, the value used for map entries without an
    /// explicit value.
    fn is_unit(&self) -> bool {
        false
    }
}

impl<T: FmtRepr + ?Sized> FmtRepr for &T {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        (*self).fmt(options, f)
    }

    fn get_type(&self) -> ReprType {
        (*self).get_type()
    }

    fn is_unit(&self) -> bool {
        (*self).is_unit()
    }
}

impl FmtRepr for Bit {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        if options.normalized || options.compact {
            f.write_str("bit<'B")?;
            f.write_str(&self.to_binary_string())?;
            return f.write_str("'>");
        }
        if self.is_empty() {
            return f.write_char('.');
        }
        if self.is_true() {
            return f.write_str("true");
        }
        if self.is_false() {
            return f.write_str("false");
        }
        f.write_str("bit'")?;
        f.write_str(&self.to_binary_string())?;
        f.write_char('\'')
    }

    fn get_type(&self) -> ReprType {
        ReprType::Bit
    }

    fn is_unit(&self) -> bool {
        self.is_empty()
    }
}

impl FmtRepr for Int {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        if options.normalized || options.compact {
            f.write_str("integer<'")?;
            if self.is_negative() {
                f.write_char('-')?;
            } else if self.is_positive() {
                f.write_char('+')?;
            }
            f.write_char('D')?;
            write!(f, "{}", self.magnitude())?;
            return f.write_str("'>");
        }
        if self.is_negative() {
            f.write_str("0-")?;
        }
        write!(f, "{}", self.magnitude())
    }

    fn get_type(&self) -> ReprType {
        ReprType::Int
    }
}

impl FmtRepr for Decimal {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        if options.normalized || options.compact {
            f.write_str("decimal<'")?;
            decimal_normalized(self, f)?;
            return f.write_str("'>");
        }
        let plain = self.to_plain_string();
        let (sign, body) = match plain.strip_prefix('-') {
            Some(body) => ("-", body),
            None => ("", plain.as_str()),
        };
        if sign == "-" {
            f.write_str("0-")?;
        }
        f.write_str(body)?;
        if !body.contains('.') {
            f.write_str(".0")?;
        }
        Ok(())
    }

    fn get_type(&self) -> ReprType {
        ReprType::Decimal
    }
}

fn decimal_normalized(decimal: &Decimal, f: &mut dyn Write) -> std::fmt::Result {
    if decimal.is_negative() {
        f.write_char('-')?;
    } else if decimal.is_positive() {
        f.write_char('+')?;
    }
    f.write_char('E')?;
    write!(f, "{}", decimal.order_of_magnitude())?;
    f.write_char('*')?;
    let (significand, _) = decimal.abs().into_bigint_and_scale();
    let scale = (decimal.digits() - 1) as i64;
    let significand = BigDecimal::from_bigint(significand, scale);
    let no_frac = significand.fractional_digit_count() <= 0;
    let mut writer = &mut *f;
    significand.write_plain_string(&mut writer)?;
    if no_frac {
        f.write_char('.')?;
    }
    Ok(())
}

impl FmtRepr for Text {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        if self.is_lean() {
            if options.normalized || options.compact {
                f.write_char('_')?;
                return fmt_text_literal(self.as_str(), f);
            }
            if plain_form(self.as_str()) {
                return f.write_str(self.as_str());
            }
            f.write_char('_')?;
            return fmt_text_literal(self.as_str(), f);
        }
        if options.compact || !options.pretty {
            return fmt_text_literal(self.as_str(), f);
        }
        fmt_text_multiline(self.as_str(), f)
    }

    fn get_type(&self) -> ReprType {
        if self.is_lean() { ReprType::LeanText } else { ReprType::Text }
    }
}

/// True when a lean text can be written literally in a value position.
fn plain_form(text: &str) -> bool {
    if text.is_empty() || !text.chars().all(is_word_char) {
        return false;
    }
    if is_keyword(text) {
        return false;
    }
    !text.starts_with(|c: char| c.is_ascii_digit())
}

fn map_key_form(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c != ':' && is_word_char(c))
}

fn is_keyword(text: &str) -> bool {
    matches!(text, "_" | "." | "true" | "false")
}

fn is_word_char(c: char) -> bool {
    matches!(c, '\u{20}' ..= '\u{7e}') && !is_delimiter(c)
}

fn is_delimiter(c: char) -> bool {
    matches!(c, ' ' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '\'')
}

fn fmt_text_multiline(text: &str, f: &mut dyn Write) -> std::fmt::Result {
    for line in text.split_inclusive('\n') {
        fmt_text_line(line, f)?;
    }
    if text.is_empty() || text.ends_with('\n') {
        f.write_str("''")?;
    }
    Ok(())
}

fn fmt_text_line(s: &str, f: &mut dyn Write) -> std::fmt::Result {
    let (line, end) = if let Some(line) = s.strip_suffix("\r\n") {
        (line, "\r\n")
    } else if let Some(line) = s.strip_suffix('\n') {
        (line, "\n")
    } else {
        (s, "")
    };
    fmt_text_literal(line, f)?;
    match end {
        "" => Ok(()),
        "\n" => f.write_str("|\n"),
        "\r\n" => f.write_str("/\n"),
        _ => unreachable!(),
    }
}

fn fmt_text_literal(text: &str, f: &mut dyn Write) -> std::fmt::Result {
    f.write_char('\'')?;
    let mut open = true;
    for c in text.chars() {
        if c == '\'' {
            if open {
                f.write_char('\'')?;
                open = false;
            }
            f.write_char('^')?;
        } else if is_normal(c) {
            if !open {
                f.write_char('\'')?;
                open = true;
            }
            f.write_char(c)?;
        } else {
            if open {
                f.write_char('\'')?;
                open = false;
            }
            f.write_char('#')?;
            write!(f, "{:x}", c as u32)?;
        }
    }
    if open { f.write_char('\'') } else { f.write_str("''") }
}

/// Characters that can be written literally in a text literal without
/// affecting direction or combining with neighbors.
fn is_normal(c: char) -> bool {
    const INCLUDE_RANGES: &[(u32, u32)] = &[
        (0x20, 0x7e),
        (0xa0, 0xac),
        (0xae, 0xff),
        (0x100, 0x24f),
        (0x250, 0x2af),
        (0x2b0, 0x2ff),
        (0x370, 0x3ff),
        (0x400, 0x52f),
        (0x530, 0x58f),
        (0x10a0, 0x10ff),
        (0x3040, 0x309f),
        (0x30a0, 0x30ff),
        (0x1100, 0x11ff),
        (0x3130, 0x318f),
        (0xac00, 0xd7af),
        (0x4e00, 0x9fff),
        (0x3400, 0x4dbf),
        (0xf900, 0xfaff),
        (0x20000, 0x2a6df),
        (0x2000, 0x200a),
        (0x2010, 0x2027),
        (0x2030, 0x205f),
        (0x20a0, 0x20cf),
        (0x2100, 0x214f),
        (0x2150, 0x218f),
        (0x2190, 0x21ff),
        (0x2200, 0x22ff),
        (0x2300, 0x23ff),
        (0x2400, 0x243f),
        (0x25a0, 0x25ff),
        (0x2700, 0x27bf),
        (0x2e00, 0x2e7f),
        (0xff00, 0xffef),
    ];
    const EXCLUDE: &[(u32, u32)] = &[
        (0xad, 0xad),
        (0x200b, 0x200f),
        (0x2028, 0x202e),
        (0x2060, 0x206f),
        (0x0300, 0x036f),
        (0x1ab0, 0x1aff),
        (0x20d0, 0x20ff),
        (0xfe00, 0xfe0f),
        (0xfe20, 0xfe2f),
        (0x0590, 0x05ff),
        (0x0600, 0x06ff),
        (0x0700, 0x074f),
        (0x0750, 0x077f),
        (0x08a0, 0x08ff),
        (0xfb50, 0xfdff),
        (0xfe70, 0xfeff),
        (0x0900, 0x097f),
        (0x0980, 0x09ff),
        (0x0a00, 0x0a7f),
        (0x0a80, 0x0aff),
        (0x0b00, 0x0b7f),
        (0x0b80, 0x0bff),
        (0x0c00, 0x0c7f),
        (0x0c80, 0x0cff),
        (0x0d00, 0x0d7f),
        (0x0e00, 0x0e7f),
        (0x0e80, 0x0eff),
        (0x0f00, 0x0fff),
        (0xd800, 0xdfff),
        (0xe000, 0xf8ff),
        (0xfdd0, 0xfdef),
        (0xfffe, 0xffff),
        (0x1fffe, 0x1ffff),
        (0x2fffe, 0x2ffff),
        (0x3fffe, 0x3ffff),
        (0x4fffe, 0x4ffff),
        (0x5fffe, 0x5ffff),
        (0x6fffe, 0x6ffff),
        (0x7fffe, 0x7ffff),
        (0x8fffe, 0x8ffff),
        (0x9fffe, 0x9ffff),
        (0xafffe, 0xaffff),
        (0xbfffe, 0xbffff),
        (0xcfffe, 0xcffff),
        (0xdfffe, 0xdffff),
        (0xefffe, 0xeffff),
        (0xffffe, 0xfffff),
        (0x10fffe, 0x10ffff),
    ];
    let cp = c as u32;
    if !INCLUDE_RANGES.iter().any(|&(s, e)| s <= cp && cp <= e) {
        return false;
    }
    !EXCLUDE.iter().any(|&(s, e)| s <= cp && cp <= e)
}

impl<T: FmtRepr> FmtRepr for List<T> {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        let (open, close) = if self.is_tuple() { ('(', ')') } else { ('[', ']') };
        if self.is_empty() {
            f.write_char(open)?;
            return f.write_char(close);
        }
        let pretty = options.pretty && !options.compact && self.len() >= 2;
        f.write_char(open)?;
        if pretty {
            f.write_char('\n')?;
            for item in self.iter() {
                let mut indent = Indent::new(f);
                item.fmt(options, &mut indent)?;
                indent.write_char(',')?;
                f.write_char('\n')?;
            }
        } else {
            for (index, item) in self.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                item.fmt(options, f)?;
            }
        }
        f.write_char(close)
    }

    fn get_type(&self) -> ReprType {
        if self.is_tuple() { ReprType::Tuple } else { ReprType::List }
    }
}

impl<T: FmtRepr> FmtRepr for Map<T> {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        if self.is_empty() {
            return f.write_str("{}");
        }
        let pretty = options.pretty && !options.compact && self.len() >= 2;
        f.write_char('{')?;
        if pretty {
            f.write_char('\n')?;
            for (key, value) in self.iter() {
                let mut indent = Indent::new(f);
                fmt_map_entry(key, value, options, &mut indent)?;
                indent.write_char(',')?;
                f.write_char('\n')?;
            }
        } else {
            for (index, (key, value)) in self.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                fmt_map_entry(key, value, options, f)?;
            }
        }
        f.write_char('}')
    }

    fn get_type(&self) -> ReprType {
        ReprType::Map
    }
}

fn fmt_map_entry(
    key: &str, value: &dyn FmtRepr, options: FmtOptions, f: &mut dyn Write,
) -> std::fmt::Result {
    fmt_key(key, options, f)?;
    if !options.normalized && !options.compact && value.is_unit() {
        return Ok(());
    }
    f.write_str(" : ")?;
    value.fmt(options, f)
}

fn fmt_key(key: &str, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
    let quoted = options.normalized || options.compact;
    if quoted || !map_key_form(key) {
        fmt_text_literal(key, f)?;
    } else {
        f.write_str(key)?;
    }
    Ok(())
}

impl<T: FmtRepr> FmtRepr for KeyValue<T> {
    fn fmt(&self, options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        fmt_key(self.key(), options, f)?;
        f.write_str(" : ")?;
        self.value().fmt(options, f)
    }

    fn get_type(&self) -> ReprType {
        ReprType::KeyValue
    }
}

impl<T: FmtRepr> FmtRepr for Tree<T> {
    fn fmt(&self, mut options: FmtOptions, f: &mut dyn Write) -> std::fmt::Result {
        options.pretty = false;
        let allow_semicolon = !options.normalized && !options.compact;
        fmt_tree_sequence(self, options, allow_semicolon, f)
    }

    fn get_type(&self) -> ReprType {
        ReprType::Tree
    }
}

fn fmt_tree_sequence<T: FmtRepr>(
    tree: &Tree<T>, options: FmtOptions, allow_semicolon: bool, f: &mut dyn Write,
) -> std::fmt::Result {
    if tree.is_leaf() {
        return fmt_tree_value(tree.root(), options, f);
    }
    let semicolon_style = !options.normalized && !options.compact;
    match tree.left() {
        None => f.write_char('_')?,
        Some(left) => fmt_tree_left(left, options, allow_semicolon, semicolon_style, f)?,
    }
    f.write_char(' ')?;
    fmt_tree_value(tree.root(), options, f)?;
    f.write_char(' ')?;
    match tree.right() {
        None => f.write_char('_')?,
        Some(right) => fmt_tree_right(right, options, f)?,
    }
    Ok(())
}

fn fmt_tree_left<T: FmtRepr>(
    tree: &Tree<T>, options: FmtOptions, allow_semicolon: bool, semicolon_style: bool,
    f: &mut dyn Write,
) -> std::fmt::Result {
    if tree.is_leaf() {
        if tree.root().get_type() == ReprType::Tree {
            if allow_semicolon && semicolon_style {
                tree.root().fmt(options, f)?;
                return f.write_char(';');
            }
            f.write_char('<')?;
            tree.root().fmt(options, f)?;
            return f.write_char('>');
        }
        return fmt_tree_value(tree.root(), options, f);
    }
    f.write_char('<')?;
    fmt_tree_sequence(tree, options, semicolon_style, f)?;
    f.write_char('>')
}

fn fmt_tree_right<T: FmtRepr>(
    tree: &Tree<T>, options: FmtOptions, f: &mut dyn Write,
) -> std::fmt::Result {
    if tree.is_leaf() {
        return fmt_tree_value(tree.root(), options, f);
    }
    fmt_tree_sequence(tree, options, false, f)
}

fn fmt_tree_value<T: FmtRepr>(
    value: &T, options: FmtOptions, f: &mut dyn Write,
) -> std::fmt::Result {
    if matches!(value.get_type(), ReprType::Tree | ReprType::KeyValue) {
        f.write_char('<')?;
        value.fmt(options, f)?;
        return f.write_char('>');
    }
    value.fmt(options, f)
}

struct Indent<'a> {
    writer: &'a mut dyn Write,
    on_newline: bool,
}

impl<'a> Indent<'a> {
    fn new(writer: &'a mut dyn Write) -> Self {
        Indent { writer, on_newline: true }
    }
}

impl Write for Indent<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for s in s.split_inclusive('\n') {
            if self.on_newline {
                self.writer.write_str("    ")?;
            }
            self.on_newline = s.ends_with('\n');
            self.writer.write_str(s)?;
        }
        Ok(())
    }

    fn write_char(&mut self, c: char) -> std::fmt::Result {
        if self.on_newline {
            self.writer.write_str("    ")?;
        }
        self.on_newline = c == '\n';
        self.writer.write_char(c)
    }
}

macro_rules! impl_display_debug_for_fmt_repr {
    (<$repr:tt> $ty:ident <$($arg:tt),*>) => {
        impl<$repr: FmtRepr> Display for $ty<$($arg),*> {
            fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
                FmtRepr::fmt(self, FmtOptions::from(&*f), f)
            }
        }
        impl<$repr: FmtRepr> Debug for $ty<$($arg),*> {
            fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
                FmtRepr::fmt(self, FmtOptions::from(&*f), f)
            }
        }
    };
    ($ty:ty) => {
        impl Display for $ty {
            fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
                FmtRepr::fmt(self, FmtOptions::from(&*f), f)
            }
        }
        impl Debug for $ty {
            fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
                FmtRepr::fmt(self, FmtOptions::from(&*f), f)
            }
        }
    };
}

impl_display_debug_for_fmt_repr!(Bit);
impl_display_debug_for_fmt_repr!(Int);
impl_display_debug_for_fmt_repr!(Decimal);
impl_display_debug_for_fmt_repr!(Text);
impl_display_debug_for_fmt_repr!(<T> List<T>);
impl_display_debug_for_fmt_repr!(<T> Map<T>);
impl_display_debug_for_fmt_repr!(<T> Tree<T>);
impl_display_debug_for_fmt_repr!(<T> KeyValue<T>);
