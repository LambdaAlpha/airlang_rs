use std::fmt::Display;

use crate::error::ParseError;
use crate::lexicon::is_delimiter;
use crate::lexicon::is_graphic;
use crate::schema::SchemaSet;
use crate::type_::Bit;
use crate::type_::Decimal;
use crate::type_::Int;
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
    + From<Tree<Self>> {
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

#[derive(Copy, Clone)]
enum Stop {
    Eof,
    Char(char),
    Chars(&'static [char]),
}

impl Stop {
    fn has(self, c: char) -> bool {
        match self {
            Stop::Eof => false,
            Stop::Char(stop_c) => stop_c == c,
            Stop::Chars(chars) => chars.contains(&c),
        }
    }
}

const STOP_LIST: &[char] = &[',', ']'];
const STOP_TUPLE: &[char] = &[',', ')'];
const STOP_MAP_VALUE: &[char] = &[',', '}'];
const STOP_MAP_KEY: &[char] = &[',', '}', ':'];
const STOP_GROUP: &[char] = &['>'];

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

/// What a void sequence (whitespace and comments) ended with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum VoidEnd {
    None,
    Space,
    Comment,
}

/// The syntax context that determines bare-word and separator rules.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctx {
    Unbounded,
    Regular,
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

    fn is_tuple(self) -> bool {
        matches!(self, ContainerKind::Tuple)
    }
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
        match stop {
            Stop::Eof => self.at_eof(),
            Stop::Char(c) => self.peek() == Some(c),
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

    fn skip_void(
        &mut self, stop: Stop, mut end: VoidEnd, mut allow_comment: bool,
    ) -> Result<VoidEnd, ParseError> {
        loop {
            if self.skip_ws() {
                end = VoidEnd::Space;
                allow_comment = true;
                continue;
            }
            if allow_comment && self.at_comment() {
                self.parse_comment(stop)?;
                end = VoidEnd::Comment;
                allow_comment = false;
                continue;
            }
            break;
        }
        if end == VoidEnd::Comment && !self.at_void_end(stop) {
            return Err(self.err("a comment must be followed by whitespace before a value"));
        }
        Ok(end)
    }

    fn skip_leading_void(&mut self, stop: Stop) -> Result<VoidEnd, ParseError> {
        self.skip_void(stop, VoidEnd::None, true)
    }

    fn skip_trailing_void(&mut self, stop: Stop) -> Result<VoidEnd, ParseError> {
        self.skip_void(stop, VoidEnd::None, false)
    }

    fn at_void_end(&self, stop: Stop) -> bool {
        self.at_eof() || self.peek() == Some(';') || self.at_stop(stop)
    }

    fn parse_comment(&mut self, stop: Stop) -> Result<(), ParseError> {
        self.need('!')?;
        self.parse_node_value("`_` is not a comment payload", stop)?;
        Ok(())
    }

    fn parse_unbounded_form(&mut self, stop: Stop) -> Result<T, ParseError> {
        let mut nodes = Vec::new();
        let mut after_semicolon = false;
        let mut need_void = false;
        loop {
            let void_end = if need_void {
                self.skip_trailing_void(stop)?
            } else {
                self.skip_leading_void(stop)?
            };
            if self.at_unbounded_end(stop)? {
                break;
            }
            if self.peek() == Some(';') {
                if after_semicolon {
                    return Err(self.err("consecutive semicolons are not allowed"));
                }
                if nodes.is_empty() || nodes.len().is_multiple_of(2) {
                    return Err(self.err("a semicolon must follow an odd number of bounded forms"));
                }
                let pos = self.pos;
                self.bump();
                let value = self.fold_unbounded_form(std::mem::take(&mut nodes))?;
                nodes.push(Node::Value { value, pos });
                after_semicolon = true;
                need_void = true;
                continue;
            }
            if need_void && void_end == VoidEnd::None {
                return Err(self.err("expected separation between forms"));
            }
            let node = self.parse_node(Ctx::Unbounded, stop)?;
            nodes.push(node);
            after_semicolon = false;
            need_void = true;
        }
        self.fold_unbounded_form(nodes)
    }

    fn at_unbounded_end(&self, stop: Stop) -> Result<bool, ParseError> {
        if self.at_stop(stop) {
            return Ok(true);
        }
        if self.at_eof() {
            return Err(self.err("unexpected end of input"));
        }
        Ok(false)
    }

    fn fold_unbounded_form(&self, forms: Vec<Node<T>>) -> Result<T, ParseError> {
        let len = forms.len();
        if len == 0 {
            return Err(self.err("expected a form"));
        }
        if len.is_multiple_of(2) {
            return Err(self.err("an unbounded form needs an odd number of forms"));
        }
        if len == 1 {
            let form = forms.into_iter().next().unwrap();
            return form.into_value(self.input, "`_` is only allowed in an operand position");
        }
        self.build_tree(forms.into_iter()).map(T::from)
    }

    fn build_tree<I>(&self, forms: I) -> Result<Tree<T>, ParseError>
    where I: DoubleEndedIterator<Item = Node<T>> {
        let mut forms = forms;
        let mut right = match forms.next_back().unwrap() {
            Node::Value { value, .. } => Some(Box::new(Tree::leaf(value))),
            Node::Empty { .. } => None,
        };
        let mut root = forms.next_back().unwrap();
        let mut left = forms.next_back().unwrap();
        loop {
            let left_pos = left.pos();
            let left_leaf = match left {
                Node::Value { value, .. } => Some(Box::new(Tree::leaf(value))),
                Node::Empty { .. } => None,
            };
            let root_value = match root {
                Node::Value { value, .. } => value,
                Node::Empty { pos } => {
                    return Err(self.err_at(pos, "`_` is not allowed in a root position"));
                },
            };
            if left_leaf.is_none() && right.is_none() {
                return Err(self.err_at(left_pos, "a tree node needs at least one child"));
            }
            let tree = Tree::new(left_leaf, root_value, right.take());
            let Some(next_root) = forms.next_back() else {
                return Ok(tree);
            };
            root = next_root;
            left = forms.next_back().unwrap();
            right = Some(Box::new(tree));
        }
    }

    fn parse_node(&mut self, ctx: Ctx, stop: Stop) -> Result<Node<T>, ParseError> {
        let pos = self.pos;
        match self.peek() {
            Some('\'') => {
                let value = T::from(Text::new(self.parse_text()?));
                Ok(Node::Value { value, pos })
            },
            Some('(' | '[' | '{') => {
                let value = self.parse_container(stop)?.into_repr();
                Ok(Node::Value { value, pos })
            },
            Some('<') => {
                let value = self.parse_group()?;
                Ok(Node::Value { value, pos })
            },
            Some(c @ (')' | ']' | '}' | '>' | ',' | ';')) => {
                Err(self.err(format!("unexpected `{c}`")))
            },
            Some(_) => self.parse_word_node(pos, ctx, stop),
            None => Err(self.err("expected a form")),
        }
    }

    fn parse_node_value(
        &mut self, empty_message: &'static str, stop: Stop,
    ) -> Result<T, ParseError> {
        self.parse_node(Ctx::Unbounded, stop)?.into_value(self.input, empty_message)
    }

    fn parse_compact_value(&mut self, stop: Stop) -> Result<T, ParseError> {
        self.parse_node(Ctx::Compact, stop)?.into_value(self.input, "`_` is not allowed here")
    }

    fn parse_word_node(&mut self, pos: usize, ctx: Ctx, stop: Stop) -> Result<Node<T>, ParseError> {
        let word = self.parse_word(is_word_char)?;
        if self.peek().is_some_and(is_delimited_start) {
            let value = self.parse_prefix(word, pos, stop)?;
            return Ok(Node::Value { value, pos });
        }
        if word == "_" && ctx == Ctx::Unbounded {
            return Ok(Node::Empty { pos });
        }
        let value = if let Some(f) = self.schemas.keyword_fn(word) {
            f(word).map_err(|e| self.err_at(pos, e.to_string()))?
        } else if let Some(f) = word.chars().next().and_then(|c| self.schemas.first_fn(c)) {
            f(word).map_err(|e| self.err_at(pos, e.to_string()))?
        } else {
            T::from(Text::id(word.to_owned()))
        };
        Ok(Node::Value { value, pos })
    }

    fn parse_word(&mut self, keep: impl Fn(char) -> bool) -> Result<&'a str, ParseError> {
        let start = self.pos;
        while self.peek().is_some_and(&keep) {
            self.bump();
        }
        if self.pos == start {
            return Err(self.err("expected a word"));
        }
        Ok(&self.input[start .. self.pos])
    }

    fn parse_prefix(&mut self, word: &str, start: usize, stop: Stop) -> Result<T, ParseError> {
        if !self.schemas.contains(word) {
            return Err(self.unknown_schema(word, start));
        }
        let parameter = self.parse_value_parameter(stop)?;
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

    fn parse_value_parameter(&mut self, stop: Stop) -> Result<T, ParseError> {
        match self.peek() {
            Some('<') => self.parse_group(),
            Some('\'') => Ok(T::from(Text::new(self.parse_text()?))),
            Some('(' | '[' | '{') => Ok(self.parse_container(stop)?.into_repr()),
            _ => Err(self.err("expected a schema parameter")),
        }
    }

    fn parse_tail_into(
        &mut self, container: &mut Container<T>, stop: Stop,
    ) -> Result<(), ParseError> {
        let start = self.pos;
        let value = match self.peek() {
            Some(c) if stop.has(c) => return Ok(()),
            Some(c) if is_delimited_start(c) => {
                self.parse_node_value("`_` is not a tail element", stop)?
            },
            Some(c) if is_word_char(c) => {
                let word = self.parse_word(is_word_char)?;
                if !self.peek().is_some_and(is_delimited_start) {
                    return Err(self.err("a tail element must be delimited"));
                }
                self.parse_prefix(word, start, stop)?
            },
            _ => return Ok(()),
        };
        if !container.append_tail_element(value) {
            return Err(self.err("duplicate empty map key"));
        }
        Ok(())
    }

    fn parse_group(&mut self) -> Result<T, ParseError> {
        self.need('<')?;
        let value = self.parse_unbounded_form(Stop::Chars(STOP_GROUP))?;
        self.need('>')?;
        Ok(value)
    }

    fn parse_container(&mut self, stop: Stop) -> Result<Container<T>, ParseError> {
        let (kind, ctx) = self.parse_container_open()?;
        let mut container = match kind {
            ContainerKind::Map => Container::Map(self.parse_map_body(ctx)?),
            ContainerKind::List | ContainerKind::Tuple => {
                Container::List(self.parse_list_body(kind.close(), kind.is_tuple(), ctx)?)
            },
        };
        self.parse_tail_into(&mut container, stop)?;
        Ok(container)
    }

    fn parse_container_open(&mut self) -> Result<(ContainerKind, Ctx), ParseError> {
        let kind = self
            .peek()
            .and_then(ContainerKind::from_open)
            .ok_or_else(|| self.err("expected a container"))?;
        self.bump();
        let ctx = if self.take(',') { Ctx::Compact } else { Ctx::Regular };
        Ok((kind, ctx))
    }

    fn parse_list_body(
        &mut self, close: char, tuple: bool, ctx: Ctx,
    ) -> Result<List<T>, ParseError> {
        let stop = if close == ']' { STOP_LIST } else { STOP_TUPLE };
        let missing = format!("expected `,` or `{close}`");
        let void_end = if ctx == Ctx::Compact {
            self.skip_trailing_void(Stop::Chars(stop))?
        } else {
            self.skip_leading_void(Stop::Chars(stop))?
        };
        let mut items = Vec::new();
        if self.take(close) {
            return Ok(List::with_flag(items, tuple));
        }
        if ctx == Ctx::Compact && void_end == VoidEnd::None {
            return Err(self.err("expected separation after `,`"));
        }
        loop {
            let value = if ctx == Ctx::Compact {
                self.parse_compact_value(Stop::Chars(stop))?
            } else {
                self.parse_unbounded_form(Stop::Chars(stop))?
            };
            items.push(value);
            if self.parse_separator(ctx, close, &missing)? {
                break;
            }
        }
        Ok(List::with_flag(items, tuple))
    }

    fn parse_map_body(&mut self, ctx: Ctx) -> Result<Map<T>, ParseError> {
        let void_end = if ctx == Ctx::Compact {
            self.skip_trailing_void(Stop::Char('}'))?
        } else {
            self.skip_leading_void(Stop::Char('}'))?
        };
        let mut map = Map::new();
        if self.take('}') {
            return Ok(map);
        }
        if ctx == Ctx::Compact && void_end == VoidEnd::None {
            return Err(self.err("expected separation after `,`"));
        }
        loop {
            let key = self.parse_map_key(ctx)?;
            let value = if ctx == Ctx::Compact {
                self.parse_compact_map_value()?
            } else {
                self.parse_regular_map_value()?
            };
            self.insert_map(&mut map, key, value)?;
            if self.parse_separator(ctx, '}', "expected `,` or `}` after map value")? {
                break;
            }
        }
        Ok(map)
    }

    fn parse_separator(
        &mut self, ctx: Ctx, close: char, missing: &str,
    ) -> Result<bool, ParseError> {
        if self.take(close) {
            return Ok(true);
        }
        if ctx == Ctx::Compact {
            let void_end = self.skip_trailing_void(Stop::Char(close))?;
            if self.take(close) {
                return Ok(true);
            }
            if void_end == VoidEnd::None {
                return Err(self.err(format!("expected separation or `{close}`")));
            }
            return Ok(false);
        }
        if !self.take(',') {
            return Err(self.err(missing));
        }
        let void_end = self.skip_trailing_void(Stop::Char(close))?;
        if self.take(close) {
            return Ok(true);
        }
        if void_end == VoidEnd::None {
            return Err(self.err("expected separation after `,`"));
        }
        Ok(false)
    }

    fn parse_regular_map_value(&mut self) -> Result<T, ParseError> {
        let void_end = self.skip_trailing_void(Stop::Chars(STOP_MAP_KEY))?;
        if self.peek() == Some('}') || self.peek() == Some(',') {
            return Ok(T::from(Bit::new()));
        }
        if !self.take(':') {
            if void_end == VoidEnd::None {
                return Err(self.err("expected `:` or separator after map key"));
            }
            return Err(self.err("expected `:` after map key"));
        }
        let void_end = self.skip_trailing_void(Stop::Chars(STOP_MAP_VALUE))?;
        if void_end == VoidEnd::None {
            return Err(self.err("expected separation after `:`"));
        }
        self.parse_unbounded_form(Stop::Chars(STOP_MAP_VALUE))
    }

    fn parse_compact_map_value(&mut self) -> Result<T, ParseError> {
        let void_end = self.skip_trailing_void(Stop::Char('}'))?;
        if self.at_eof() || self.peek() == Some('}') {
            return Err(self.err("expected a map value"));
        }
        if void_end == VoidEnd::None {
            return Err(self.err("expected separation between map key and value"));
        }
        self.parse_compact_value(Stop::Char('}'))
    }

    fn insert_map(&self, map: &mut Map<T>, key: String, value: T) -> Result<(), ParseError> {
        if map.insert(key, value) { Ok(()) } else { Err(self.err("duplicate map key")) }
    }

    fn parse_map_key(&mut self, ctx: Ctx) -> Result<String, ParseError> {
        match self.peek() {
            Some('\'') => self.parse_text(),
            Some(c) if is_word_char(c) && (ctx == Ctx::Compact || c != ':') => {
                let word = if ctx == Ctx::Regular {
                    self.parse_word(|c| is_word_char(c) && c != ':')?
                } else {
                    self.parse_word(is_word_char)?
                };
                Ok(word.to_owned())
            },
            Some(c) => Err(self.err(format!("expected a map key, found `{c}`"))),
            None => Err(self.err("expected a map key")),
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

fn is_hex_digit(c: char) -> bool {
    matches!(c, '0'..='9' | 'a'..='f')
}
