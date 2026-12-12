use std::collections::HashMap;
use std::error::Error;
use std::fmt::Display;
use std::fmt::Formatter;

use crate::lexicon::is_delimiter;
use crate::lexicon::is_graphic;
use crate::parser::ParseRepr;
use crate::type_::Bit;
use crate::type_::Text;

pub(crate) mod number;

type SchemaFn<T, E> = Box<dyn Fn(T) -> Result<T, E>>;
type WordFn<T, E> = Box<dyn Fn(&str) -> Result<T, E>>;

/// A set of schemas.
///
/// A prefix schema receives its parameter value; a keyword schema matches a
/// whole word; a first-character schema matches a word's first character. All
/// receive the word or parameter value and return the result value. They can
/// fail; the parser converts the error into a [`crate::ParseError`]. [`SchemaSet::new`]
/// starts empty; `SchemaSet::default` starts with the built-in schemas. `E`
/// defaults to [`SchemaError`].
pub struct SchemaSet<T, E = SchemaError> {
    schemas: HashMap<String, SchemaFn<T, E>>,
    keywords: HashMap<String, WordFn<T, E>>,
    first_chars: HashMap<char, WordFn<T, E>>,
}

impl<T, E> SchemaSet<T, E> {
    pub fn new() -> Self {
        Self { schemas: HashMap::new(), keywords: HashMap::new(), first_chars: HashMap::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty() && self.keywords.is_empty() && self.first_chars.is_empty()
    }

    pub fn len(&self) -> usize {
        self.schemas.len() + self.keywords.len() + self.first_chars.len()
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.schemas.contains_key(name)
    }

    pub(crate) fn schema_fn(&self, name: &str) -> Option<&SchemaFn<T, E>> {
        self.schemas.get(name)
    }

    pub(crate) fn keyword_fn(&self, word: &str) -> Option<&WordFn<T, E>> {
        self.keywords.get(word)
    }

    pub(crate) fn first_fn(&self, first: char) -> Option<&WordFn<T, E>> {
        self.first_chars.get(&first)
    }
}

impl<T: 'static, E: 'static> SchemaSet<T, E> {
    /// Register a prefix schema.
    pub fn schema<F>(&mut self, name: impl Into<String>, f: F) -> &mut Self
    where F: Fn(T) -> Result<T, E> + 'static {
        self.schemas.insert(name.into(), Box::new(f));
        self
    }

    /// Register a keyword schema.
    pub fn keyword<F>(&mut self, word: impl Into<String>, f: F) -> &mut Self
    where F: Fn(&str) -> Result<T, E> + 'static {
        self.keywords.insert(word.into(), Box::new(f));
        self
    }

    /// Register a first-character schema.
    ///
    /// The first character must be a graphic character, must not be a
    /// delimiter, and must not be an ASCII letter.
    pub fn first<F>(&mut self, first: char, f: F) -> &mut Self
    where F: Fn(&str) -> Result<T, E> + 'static {
        assert!(valid_first(first), "invalid first-character schema `{first}`");
        self.first_chars.insert(first, Box::new(f));
        self
    }
}

impl<T: ParseRepr> Default for SchemaSet<T> {
    fn default() -> Self {
        let mut schemas = Self::new();
        schemas.schema("bit", builtin_bit::<T>);
        schemas.schema("integer", builtin_integer::<T>);
        schemas.schema("decimal", builtin_decimal::<T>);
        schemas.schema("_", builtin_lean_text::<T>);
        for first in '0' ..= '9' {
            schemas.first(first, builtin_number::<T>);
        }
        schemas.keyword(".", builtin_unit::<T>);
        schemas.keyword("true", builtin_true::<T>);
        schemas.keyword("false", builtin_false::<T>);
        schemas
    }
}

fn valid_first(c: char) -> bool {
    is_graphic(c) && !c.is_ascii_alphabetic() && !is_delimiter(c)
}

/// Built-in schema for words that start with a digit.
pub fn builtin_number<T: ParseRepr>(word: &str) -> Result<T, SchemaError> {
    let number = number::parse_word_number(word)
        .ok_or_else(|| SchemaError::new(format!("invalid number `{word}`")))?;
    Ok(match number {
        number::Number::Int(int) => T::from(int),
        number::Number::Decimal(decimal) => T::from(decimal),
    })
}

/// Built-in schema for the `.` keyword.
pub fn builtin_unit<T: ParseRepr>(_: &str) -> Result<T, SchemaError> {
    Ok(T::from(Bit::new()))
}

/// Built-in schema for the `true` keyword.
pub fn builtin_true<T: ParseRepr>(_: &str) -> Result<T, SchemaError> {
    Ok(T::from(Bit::from_bool(true)))
}

/// Built-in schema for the `false` keyword.
pub fn builtin_false<T: ParseRepr>(_: &str) -> Result<T, SchemaError> {
    Ok(T::from(Bit::from_bool(false)))
}

/// Built-in bit schema.
pub fn builtin_bit<T: ParseRepr>(value: T) -> Result<T, SchemaError> {
    let text = text_parameter(&value)?;
    let bit = parse_bit(text).ok_or_else(|| SchemaError::new("invalid bit literal"))?;
    Ok(T::from(bit))
}

/// Built-in integer schema.
pub fn builtin_integer<T: ParseRepr>(value: T) -> Result<T, SchemaError> {
    let text = text_parameter(&value)?;
    let int = number::parse_int_content(text)
        .ok_or_else(|| SchemaError::new("invalid integer literal"))?;
    Ok(T::from(int))
}

/// Built-in decimal schema.
pub fn builtin_decimal<T: ParseRepr>(value: T) -> Result<T, SchemaError> {
    let text = text_parameter(&value)?;
    let decimal = number::parse_decimal_content(text)
        .ok_or_else(|| SchemaError::new("invalid decimal literal"))?;
    Ok(T::from(decimal))
}

/// Built-in schema for the `_` lean text prefix.
pub fn builtin_lean_text<T: ParseRepr>(value: T) -> Result<T, SchemaError> {
    let text = text_parameter(&value)?;
    if !text.chars().all(is_graphic) {
        return Err(SchemaError::new("a lean text must consist of printable ASCII characters"));
    }
    Ok(T::from(Text::lean(text.to_owned())))
}

fn text_parameter<T: ParseRepr>(value: &T) -> Result<&str, SchemaError> {
    value.as_text().ok_or_else(|| SchemaError::new("expected a text parameter"))
}

fn parse_bit(text: &str) -> Option<Bit> {
    if let Some(rest) = text.strip_prefix('B') {
        return Bit::from_binary(rest);
    }
    if let Some(rest) = text.strip_prefix('X') {
        return Bit::from_hex(rest);
    }
    Bit::from_binary(text)
}

/// The default schema error type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaError {
    message: String,
}

impl SchemaError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for SchemaError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for SchemaError {}
