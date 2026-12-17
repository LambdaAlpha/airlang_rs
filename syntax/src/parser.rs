use std::fmt::Display;

use crate::error::ParseError;
use crate::lexicon::is_delimiter;
use crate::lexicon::is_graphic;
use crate::schema::SchemaSet;
use crate::type_::Bit;
use crate::type_::Decimal;
use crate::type_::Int;
use crate::type_::KeyValue;
use crate::type_::List;
use crate::type_::Map;
use crate::type_::Text;
use crate::type_::Tree;

/// Values that can be produced by the parser.
pub trait ParseRepr:
    'static
    + From<Bit>
    + From<Int>
    + From<Decimal>
    + From<Text>
    + From<List<Self>>
    + From<Map<Self>>
    + From<Tree<Self>>
    + From<KeyValue<Self>> {
    fn as_text(&self) -> Option<&str>;
}

/// Parse a value with the default schema set.
pub fn parse<T: ParseRepr>(src: &str) -> Result<T, ParseError> {
    parse_with(src, &SchemaSet::<T>::default())
}

/// Parse a value with a schema set.
pub fn parse_with<T: ParseRepr, E: Display>(
    src: &str, schemas: &SchemaSet<T, E>,
) -> Result<T, ParseError> {
    Parser::new(src, schemas).parse_value()
}

/// Where an unbounded form ends. EOF ends every unbounded form; callers that
/// require a closing delimiter report the missing delimiter themselves.
#[derive(Copy, Clone)]
enum Stop {
    Eof,
    Chars(&'static [char]),
}

const STOP_LIST: &[char] = &[',', ']'];
const STOP_TUPLE: &[char] = &[',', ')'];
const STOP_MAP: &[char] = &[',', '}'];
const STOP_GROUP: &[char] = &['>'];

/// The position of a parsed form. `Empty` is the `_` hole of an unbounded form.
enum Node<T> {
    Value { value: T, pos: usize },
    Empty { pos: usize },
}

impl<T> Node<T> {
    fn pos(&self) -> usize {
        match self {
            Node::Value { pos, .. } | Node::Empty { pos } => *pos,
        }
    }

    fn into_value(self, input: &str, empty_message: &'static str) -> Result<T, ParseError> {
        match self {
            Node::Value { value, .. } => Ok(value),
            Node::Empty { pos } => Err(ParseError::new(input, pos, empty_message)),
        }
    }

    fn into_leaf(self) -> Option<Box<Tree<T>>> {
        match self {
            Node::Value { value, .. } => Some(Box::new(Tree::leaf(value))),
            Node::Empty { .. } => None,
        }
    }
}

enum Container<T> {
    List(List<T>),
    Map(Map<T>),
}

impl<T: ParseRepr> Container<T> {
    fn into_repr(self) -> T {
        match self {
            Container::List(list) => T::from(list),
            Container::Map(map) => T::from(map),
        }
    }

    fn append_tail_element(&mut self, value: T) -> bool {
        match self {
            Container::List(list) => {
                list.push(value);
                true
            },
            Container::Map(map) => map.insert("", value),
        }
    }
}

/// How a bare word is interpreted in a value position.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `_` is an empty tree operand.
    Unbounded,
    /// `_` is an ordinary word.
    Compact,
}

/// The three opening delimiters that produce containers.
#[derive(Clone, Copy)]
enum ContainerKind {
    List,
    Tuple,
    Map,
}

impl ContainerKind {
    fn from_open(c: char) -> Option<Self> {
        match c {
            '[' => Some(ContainerKind::List),
            '(' => Some(ContainerKind::Tuple),
            '{' => Some(ContainerKind::Map),
            _ => None,
        }
    }

    fn close(self) -> char {
        match self {
            ContainerKind::List => ']',
            ContainerKind::Tuple => ')',
            ContainerKind::Map => '}',
        }
    }

    fn stop(self) -> Stop {
        Stop::Chars(match self {
            ContainerKind::List => STOP_LIST,
            ContainerKind::Tuple => STOP_TUPLE,
            ContainerKind::Map => STOP_MAP,
        })
    }

    fn is_tuple(self) -> bool {
        matches!(self, ContainerKind::Tuple)
    }
}

/// The result of looking for a key's `:` suffix.
struct KeySuffix {
    colon: bool,
    void: bool,
}

/// A word form: either a bare word or a prefix-delimited form.
enum WordForm<'a, T> {
    Prefixed(T),
    Bare(&'a str),
}

/// The result of parsing a sequence that starts at an odd position.
struct Sequence<T> {
    value: SequenceValue<T>,
    /// True when parsing stopped at a semicolon, which was consumed.
    semicolon: bool,
}

impl<T> Sequence<T> {
    fn complete(value: SequenceValue<T>) -> Self {
        Self { value, semicolon: false }
    }

    fn before_semicolon(value: SequenceValue<T>) -> Self {
        Self { value, semicolon: true }
    }
}

enum SequenceValue<T> {
    /// A single form, which may be a `_` hole.
    Leaf(Node<T>),
    /// A complete structural tree.
    Tree(Tree<T>),
}

struct Parser<'a, T, E> {
    input: &'a str,
    pos: usize,
    schemas: &'a SchemaSet<T, E>,
}

impl<'a, T: ParseRepr, E: Display> Parser<'a, T, E> {
    fn new(input: &'a str, schemas: &'a SchemaSet<T, E>) -> Self {
        Self { input, pos: 0, schemas }
    }

    fn parse_value(mut self) -> Result<T, ParseError> {
        self.parse_unbounded_form(Stop::Eof)
    }

    fn rest(&self) -> &'a str {
        &self.input[self.pos ..]
    }

    fn at_eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn peek_second(&self) -> Option<char> {
        self.rest().chars().nth(1)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn take(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn need(&mut self, c: char) -> Result<(), ParseError> {
        if self.take(c) { Ok(()) } else { Err(self.err(format!("expected `{c}`"))) }
    }

    fn err(&self, message: impl Into<String>) -> ParseError {
        self.err_at(self.pos, message)
    }

    fn err_at(&self, pos: usize, message: impl Into<String>) -> ParseError {
        ParseError::new(self.input, pos, message)
    }

    fn at_stop(&self, stop: Stop) -> bool {
        if self.at_eof() {
            return true;
        }
        match stop {
            Stop::Eof => false,
            Stop::Chars(chars) => self.peek().is_some_and(|c| chars.contains(&c)),
        }
    }

    fn at_comment(&self) -> bool {
        self.rest().starts_with('!') && self.peek_second().is_some_and(is_delimited_start)
    }

    fn skip_ws(&mut self) -> bool {
        let mut skipped = false;
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\n') => {
                    self.bump();
                    skipped = true;
                },
                Some('\r') if self.rest().starts_with("\r\n") => {
                    self.bump();
                    self.bump();
                    skipped = true;
                },
                _ => break,
            }
        }
        skipped
    }

    /// Skips whitespace and comments.
    ///
    /// `immediate_comment` allows a comment at the current position without
    /// preceding whitespace. It is true at the start of a sequence, and false
    /// after a value or a separator, where a comment must be separated from
    /// the preceding token by whitespace.
    ///
    /// A comment itself must not be adjacent to a following value.
    fn skip_void(&mut self, mut immediate_comment: bool) -> Result<bool, ParseError> {
        let mut skipped = false;
        loop {
            if self.skip_ws() {
                skipped = true;
                immediate_comment = true;
                continue;
            }
            if immediate_comment && self.at_comment() {
                self.parse_comment()?;
                skipped = true;
                immediate_comment = false;
                if self.peek().is_some_and(is_form_start) {
                    return Err(self.err("a comment must not be adjacent to a value"));
                }
                continue;
            }
            break;
        }
        Ok(skipped)
    }

    fn skip_leading_void(&mut self) -> Result<bool, ParseError> {
        self.skip_void(true)
    }

    fn skip_trailing_void(&mut self) -> Result<bool, ParseError> {
        self.skip_void(false)
    }

    fn parse_comment(&mut self) -> Result<(), ParseError> {
        self.need('!')?;
        self.parse_delimited()?;
        Ok(())
    }

    fn parse_unbounded_form(&mut self, stop: Stop) -> Result<T, ParseError> {
        self.skip_leading_void()?;
        if self.at_stop(stop) {
            return Err(self.err("expected a form"));
        }
        let mut sequence = self.parse_unbounded_first(stop)?;
        loop {
            if !sequence.semicolon {
                return self.finish_sequence(sequence.value);
            }
            // A semicolon closes the whole prefix: fold it into one form and
            // use that form as the left child of the next root.
            let node = match sequence.value {
                SequenceValue::Leaf(node) => node,
                SequenceValue::Tree(tree) => Node::Value { value: T::from(tree), pos: self.pos },
            };
            let void = self.skip_trailing_void()?;
            if self.at_stop(stop) {
                return node.into_value(self.input, "`_` is only allowed in an operand position");
            }
            if self.peek() == Some(';') {
                return Err(self.err("consecutive semicolons are not allowed"));
            }
            if !void {
                return Err(self.err("expected separation between forms"));
            }
            sequence = self.parse_unbounded_tree(stop, node)?;
        }
    }

    /// Parses the left form of a sequence. A following semicolon stops the
    /// sequence here; otherwise the root and the recursively parsed right
    /// subtree are handled by [`Self::parse_unbounded_tree`].
    fn parse_unbounded_first(&mut self, stop: Stop) -> Result<Sequence<T>, ParseError> {
        if self.at_stop(stop) {
            return Err(self.err("an unbounded form needs an odd number of forms"));
        }
        if self.peek() == Some(';') {
            return Err(self.err("a semicolon must follow an odd number of forms"));
        }
        let (node, pending) = self.parse_odd_node(stop)?;
        let void = match pending {
            Some(void) => void,
            None => self.skip_trailing_void()?,
        };
        if self.peek() == Some(';') {
            self.bump();
            return Ok(Sequence::before_semicolon(SequenceValue::Leaf(node)));
        }
        if self.at_stop(stop) {
            return Ok(Sequence::complete(SequenceValue::Leaf(node)));
        }
        if !void {
            return Err(self.err("expected separation between forms"));
        }
        self.parse_unbounded_tree(stop, node)
    }

    /// Parses a root form and the right subtree, which starts with another
    /// left form. The semicolon flag is propagated so that the sequence entry
    /// point can fold the whole prefix.
    fn parse_unbounded_tree(
        &mut self, stop: Stop, left: Node<T>,
    ) -> Result<Sequence<T>, ParseError> {
        let left_pos = left.pos();
        let left = left.into_leaf();
        let root = self.parse_node(Mode::Unbounded)?;
        let root = root.into_value(self.input, "`_` is not allowed in a root position")?;
        let void = self.skip_trailing_void()?;
        if !void && !self.at_stop(stop) && self.peek() != Some(';') {
            return Err(self.err("expected separation between forms"));
        }
        let sequence = self.parse_unbounded_first(stop)?;
        let semicolon = sequence.semicolon;
        let right = match sequence.value {
            SequenceValue::Leaf(node) => node.into_leaf(),
            SequenceValue::Tree(tree) => Some(Box::new(tree)),
        };
        if left.is_none() && right.is_none() {
            return Err(self.err_at(left_pos, "a tree node needs at least one child"));
        }
        let tree = Tree::new(left, root, right);
        let value = SequenceValue::Tree(tree);
        if semicolon {
            Ok(Sequence::before_semicolon(value))
        } else {
            Ok(Sequence::complete(value))
        }
    }

    fn finish_sequence(&self, value: SequenceValue<T>) -> Result<T, ParseError> {
        match value {
            SequenceValue::Leaf(node) => {
                node.into_value(self.input, "`_` is only allowed in an operand position")
            },
            SequenceValue::Tree(tree) => Ok(T::from(tree)),
        }
    }

    /// Parses a form in an odd position, where a key-value pair may occur.
    ///
    /// The returned `Option<bool>` is the void that was already consumed while
    /// looking for a `:`. A word or text form may scan past its separator
    /// before it knows whether it is a key, so that scan must not be repeated.
    fn parse_odd_node(&mut self, stop: Stop) -> Result<(Node<T>, Option<bool>), ParseError> {
        let pos = self.pos;
        match self.peek() {
            Some('\'') => {
                let key = self.parse_text()?;
                let suffix = self.scan_key_suffix()?;
                if suffix.colon {
                    let value = self.parse_key_value_value(stop)?;
                    let value = T::from(KeyValue::new(key, value));
                    Ok((Node::Value { value, pos }, None))
                } else {
                    let value = T::from(Text::new(key));
                    Ok((Node::Value { value, pos }, Some(suffix.void)))
                }
            },
            Some(c) if is_word_char(c) => match self.parse_word_form(pos)? {
                WordForm::Prefixed(value) => Ok((Node::Value { value, pos }, None)),
                WordForm::Bare(word) => {
                    let suffix = self.scan_key_suffix()?;
                    if suffix.colon {
                        let value = self.parse_key_value_value(stop)?;
                        let value = T::from(KeyValue::new(word, value));
                        Ok((Node::Value { value, pos }, None))
                    } else {
                        let node = self.parse_word_value(pos, Mode::Unbounded, word)?;
                        Ok((node, Some(suffix.void)))
                    }
                },
            },
            _ => Ok((self.parse_node(Mode::Unbounded)?, None)),
        }
    }

    fn scan_key_suffix(&mut self) -> Result<KeySuffix, ParseError> {
        let void = self.skip_trailing_void()?;
        let colon = self.take(':');
        Ok(KeySuffix { colon, void })
    }

    fn parse_key_value_value(&mut self, stop: Stop) -> Result<T, ParseError> {
        if !self.skip_trailing_void()? {
            return Err(self.err("expected separation after `:`"));
        }
        self.parse_unbounded_form(stop)
    }

    fn parse_node(&mut self, mode: Mode) -> Result<Node<T>, ParseError> {
        let pos = self.pos;
        match self.peek() {
            Some(c) if is_delimited_start(c) => {
                let value = self.parse_delimited()?;
                Ok(Node::Value { value, pos })
            },
            Some(c) if is_word_char(c) => self.parse_word_node(pos, mode),
            _ => Err(self.err("expected a form")),
        }
    }

    fn parse_word_node(&mut self, pos: usize, mode: Mode) -> Result<Node<T>, ParseError> {
        match self.parse_word_form(pos)? {
            WordForm::Prefixed(value) => Ok(Node::Value { value, pos }),
            WordForm::Bare(word) => self.parse_word_value(pos, mode, word),
        }
    }

    fn parse_word_form(&mut self, pos: usize) -> Result<WordForm<'a, T>, ParseError> {
        let word = self.parse_word()?;
        if self.peek().is_some_and(is_delimited_start) {
            return Ok(WordForm::Prefixed(self.parse_prefix(word, pos)?));
        }
        Ok(WordForm::Bare(word))
    }

    fn parse_word_value(&self, pos: usize, mode: Mode, word: &str) -> Result<Node<T>, ParseError> {
        if word == "_" && mode == Mode::Unbounded {
            return Ok(Node::Empty { pos });
        }
        let value = if let Some(f) = self.schemas.keyword_fn(word) {
            f(word).map_err(|e| self.err_at(pos, e.to_string()))?
        } else if let Some(f) = word.chars().next().and_then(|c| self.schemas.first_fn(c)) {
            f(word).map_err(|e| self.err_at(pos, e.to_string()))?
        } else {
            T::from(Text::new(word.to_owned()))
        };
        Ok(Node::Value { value, pos })
    }

    fn parse_word(&mut self) -> Result<&'a str, ParseError> {
        let start = self.pos;
        while self.peek().is_some_and(is_word_char) {
            self.bump();
        }
        if self.pos == start {
            return Err(self.err("expected a word"));
        }
        Ok(&self.input[start .. self.pos])
    }

    fn parse_prefix(&mut self, word: &str, start: usize) -> Result<T, ParseError> {
        if !self.schemas.contains(word) {
            return Err(self.unknown_schema(word, start));
        }
        let parameter = self.parse_delimited()?;
        self.apply_schema(word, parameter, start)
    }

    fn apply_schema(&self, word: &str, value: T, start: usize) -> Result<T, ParseError> {
        let Some(f) = self.schemas.schema_fn(word) else {
            return Err(self.unknown_schema(word, start));
        };
        f(value).map_err(|e| schema_error(self.input, word, start, e))
    }

    fn unknown_schema(&self, word: &str, start: usize) -> ParseError {
        self.err_at(start, format!("unknown schema `{word}`"))
    }

    /// Parses a delimited form: a text, a container, or a group.
    fn parse_delimited(&mut self) -> Result<T, ParseError> {
        match self.peek() {
            Some('\'') => Ok(T::from(Text::new(self.parse_text()?))),
            Some('(' | '[' | '{') => Ok(self.parse_container()?.into_repr()),
            Some('<') => self.parse_group(),
            _ => Err(self.err("expected a delimited form")),
        }
    }

    /// Parses an element that directly follows a container: the tail-element
    /// sugar. Cascading is handled by the nested container or prefix itself.
    fn parse_tail_into(&mut self, container: &mut Container<T>) -> Result<(), ParseError> {
        let start = self.pos;
        let value = match self.peek() {
            Some(c) if is_delimited_start(c) => self.parse_delimited()?,
            Some(c) if is_word_char(c) && self.at_prefix_delimited() => {
                let word = self.parse_word()?;
                self.parse_prefix(word, start)?
            },
            _ => return Ok(()),
        };
        if !container.append_tail_element(value) {
            return Err(self.err("duplicate empty map key"));
        }
        Ok(())
    }

    /// True when a word immediately followed by a delimited form starts at the
    /// current position. Such a form is a prefix-delimited form.
    fn at_prefix_delimited(&self) -> bool {
        let rest = self.rest();
        let end = rest.find(|c: char| !is_word_char(c)).unwrap_or(rest.len());
        rest[end ..].chars().next().is_some_and(is_delimited_start)
    }

    fn parse_group(&mut self) -> Result<T, ParseError> {
        self.need('<')?;
        let value = self.parse_unbounded_form(Stop::Chars(STOP_GROUP))?;
        self.need('>')?;
        Ok(value)
    }

    fn parse_container(&mut self) -> Result<Container<T>, ParseError> {
        let (kind, compact) = self.parse_container_open()?;
        let mut container = match kind {
            ContainerKind::Map => Container::Map(self.parse_map_body(compact)?),
            ContainerKind::List | ContainerKind::Tuple => {
                Container::List(self.parse_list_body(kind, compact)?)
            },
        };
        self.parse_tail_into(&mut container)?;
        Ok(container)
    }

    fn parse_container_open(&mut self) -> Result<(ContainerKind, bool), ParseError> {
        let kind = self
            .peek()
            .and_then(ContainerKind::from_open)
            .ok_or_else(|| self.err("expected a container"))?;
        self.bump();
        let compact = self.take(',');
        Ok((kind, compact))
    }

    fn parse_list_body(
        &mut self, kind: ContainerKind, compact: bool,
    ) -> Result<List<T>, ParseError> {
        let close = kind.close();
        let mut items = Vec::new();
        let void = if compact { self.skip_trailing_void()? } else { self.skip_leading_void()? };
        if self.take(close) {
            return Ok(List::with_flag(items, kind.is_tuple()));
        }
        if compact && !void {
            return Err(self.err("expected separation after `,`"));
        }
        loop {
            let value = if compact {
                self.parse_compact_value()?
            } else {
                self.parse_unbounded_form(kind.stop())?
            };
            items.push(value);
            if self.parse_separator(compact, close)? {
                break;
            }
        }
        Ok(List::with_flag(items, kind.is_tuple()))
    }

    fn parse_map_body(&mut self, compact: bool) -> Result<Map<T>, ParseError> {
        let mut map = Map::new();
        let void = if compact { self.skip_trailing_void()? } else { self.skip_leading_void()? };
        if self.take('}') {
            return Ok(map);
        }
        if compact && !void {
            return Err(self.err("expected separation after `,`"));
        }
        loop {
            let key = self.parse_key()?;
            let value = if compact {
                self.parse_compact_map_value()?
            } else {
                self.parse_regular_map_value()?
            };
            self.insert_map(&mut map, key, value)?;
            if self.parse_separator(compact, '}')? {
                break;
            }
        }
        Ok(map)
    }

    fn parse_separator(&mut self, compact: bool, close: char) -> Result<bool, ParseError> {
        if self.take(close) {
            return Ok(true);
        }
        if compact {
            let void = self.skip_trailing_void()?;
            if self.take(close) {
                return Ok(true);
            }
            if !void {
                return Err(self.err(format!("expected separation or `{close}`")));
            }
            return Ok(false);
        }
        if !self.take(',') {
            return Err(self.err(format!("expected `,` or `{close}`")));
        }
        let void = self.skip_trailing_void()?;
        if self.take(close) {
            return Ok(true);
        }
        if !void {
            return Err(self.err("expected separation after `,`"));
        }
        Ok(false)
    }

    fn parse_regular_map_value(&mut self) -> Result<T, ParseError> {
        let suffix = self.scan_key_suffix()?;
        if suffix.colon {
            return self.parse_key_value_value(Stop::Chars(STOP_MAP));
        }
        if self.peek() == Some('}') || self.peek() == Some(',') {
            return Ok(T::from(Bit::new()));
        }
        if suffix.void {
            return Err(self.err("expected `:` after map key"));
        }
        Err(self.err("expected `:` or a separator after map key"))
    }

    fn parse_compact_map_value(&mut self) -> Result<T, ParseError> {
        let void = self.skip_trailing_void()?;
        if !self.at_form_start() {
            return Err(self.err("expected a map value"));
        }
        if !void {
            return Err(self.err("expected separation between map key and value"));
        }
        self.parse_compact_value()
    }

    fn parse_compact_value(&mut self) -> Result<T, ParseError> {
        self.parse_node(Mode::Compact)?.into_value(self.input, "`_` is not allowed here")
    }

    fn at_form_start(&self) -> bool {
        self.peek().is_some_and(is_form_start)
    }

    fn insert_map(&self, map: &mut Map<T>, key: Text, value: T) -> Result<(), ParseError> {
        if map.insert(key, value) { Ok(()) } else { Err(self.err("duplicate map key")) }
    }

    fn parse_key(&mut self) -> Result<Text, ParseError> {
        match self.peek() {
            Some('\'') => Ok(Text::new(self.parse_text()?)),
            Some(c) if is_word_char(c) => Ok(Text::new(self.parse_word()?.to_owned())),
            _ => Err(self.err("expected a map key")),
        }
    }

    fn parse_text(&mut self) -> Result<String, ParseError> {
        let mut text = String::new();
        loop {
            self.parse_text_segment(&mut text)?;
            match self.peek() {
                None => break,
                Some('\'') => {},
                Some(c) if is_text_indicator(c) => self.parse_text_indicators(&mut text)?,
                Some(_) => break,
            }
        }
        Ok(text)
    }

    fn parse_text_segment(&mut self, text: &mut String) -> Result<(), ParseError> {
        self.need('\'')?;
        let start = self.pos;
        loop {
            match self.peek() {
                Some('\'') => break,
                Some('\r' | '\n') => {
                    return Err(self.err("a text literal cannot contain a raw line break"));
                },
                Some(_) => {
                    self.bump();
                },
                None => return Err(self.err("unterminated text literal")),
            }
        }
        text.push_str(&self.input[start .. self.pos]);
        self.bump();
        Ok(())
    }

    fn parse_text_comment(&mut self) -> Result<(), ParseError> {
        self.need('!')?;
        let Some(end) = self.rest().find(['\r', '\n']) else {
            self.pos = self.input.len();
            return Err(self.err("unterminated text comment"));
        };
        self.pos += end;
        Ok(())
    }

    fn parse_text_indicators(&mut self, s: &mut String) -> Result<(), ParseError> {
        while let Some(c) = self.peek() {
            match c {
                '#' => self.parse_text_hex(s)?,
                '_' => {
                    self.bump();
                },
                '|' => {
                    self.bump();
                    s.push('\n');
                },
                '/' => {
                    self.bump();
                    s.push('\r');
                    s.push('\n');
                },
                '^' => {
                    self.bump();
                    s.push('\'');
                },
                '!' => {
                    self.parse_text_comment()?;
                    break;
                },
                _ => break,
            }
        }
        if self.take_line_end() {
            self.skip_indent();
        }
        Ok(())
    }

    fn parse_text_hex(&mut self, s: &mut String) -> Result<(), ParseError> {
        self.need('#')?;
        let start = self.pos;
        while self.peek().is_some_and(is_hex_digit) {
            self.bump();
        }
        if self.pos == start {
            return Err(self.err("expected hexadecimal digits after `#`"));
        }
        let code = &self.input[start .. self.pos];
        let value = u32::from_str_radix(code, 16)
            .map_err(|_| self.err_at(start, format!("invalid hexadecimal code `{code}`")))?;
        let c = char::from_u32(value)
            .ok_or_else(|| self.err_at(start, format!("invalid Unicode code point `{code}`")))?;
        s.push(c);
        Ok(())
    }

    fn take_line_end(&mut self) -> bool {
        if self.take('\n') {
            return true;
        }
        if self.rest().starts_with("\r\n") {
            self.bump();
            self.bump();
            return true;
        }
        false
    }

    fn skip_indent(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.bump();
        }
    }
}

fn schema_error(input: &str, word: &str, start: usize, error: impl Display) -> ParseError {
    ParseError::new(input, start, format!("schema `{word}`: {error}"))
}

fn is_text_indicator(c: char) -> bool {
    matches!(c, '#' | '_' | '|' | '/' | '^' | '!')
}

fn is_delimited_start(c: char) -> bool {
    matches!(c, '\'' | '(' | '[' | '{' | '<')
}

fn is_word_char(c: char) -> bool {
    is_graphic(c) && !is_delimiter(c)
}

fn is_form_start(c: char) -> bool {
    is_delimited_start(c) || is_word_char(c)
}

fn is_hex_digit(c: char) -> bool {
    matches!(c, '0'..='9' | 'a'..='f')
}
