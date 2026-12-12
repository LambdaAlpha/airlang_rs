use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

use crate::error::ParseError;
use crate::generator::FmtOptions;
use crate::generator::FmtRepr;
use crate::generator::ReprType;
use crate::parser::ParseRepr;
use crate::parser::parse;
use crate::type_::Bit;
use crate::type_::Decimal;
use crate::type_::Int;
use crate::type_::KeyValue;
use crate::type_::List;
use crate::type_::Map;
use crate::type_::Text;
use crate::type_::Tree;

/// The concrete syntax tree value.
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Repr {
    Bit(Bit),
    Int(Int),
    Decimal(Decimal),
    Text(Text),
    List(List<Repr>),
    Map(Map<Repr>),
    Tree(Tree<Repr>),
    KeyValue(Box<KeyValue<Repr>>),
}

impl Repr {
    pub fn text(value: impl Into<String>) -> Self {
        Repr::Text(Text::new(value))
    }

    pub fn lean_text(value: impl Into<String>) -> Self {
        Repr::Text(Text::lean(value))
    }

    pub fn list(items: Vec<Repr>) -> Self {
        Repr::List(List::new(items))
    }

    pub fn tuple(items: Vec<Repr>) -> Self {
        Repr::List(List::tuple(items))
    }

    pub fn map(entries: impl IntoIterator<Item = (String, Repr)>) -> Self {
        Repr::Map(Map::from_iter(entries))
    }

    pub fn tree(left: Option<Box<Tree<Repr>>>, root: Repr, right: Option<Box<Tree<Repr>>>) -> Self {
        Repr::Tree(Tree::new(left, root, right))
    }

    pub fn key_value(key: impl Into<String>, value: Repr) -> Self {
        Repr::KeyValue(Box::new(KeyValue::new(key, value)))
    }

    pub fn is_empty_bit(&self) -> bool {
        matches!(self, Repr::Bit(bit) if bit.is_empty())
    }
}

impl Default for Repr {
    fn default() -> Self {
        Repr::Bit(Bit::default())
    }
}

impl From<Bit> for Repr {
    fn from(value: Bit) -> Self {
        Repr::Bit(value)
    }
}

impl From<Int> for Repr {
    fn from(value: Int) -> Self {
        Repr::Int(value)
    }
}

impl From<Decimal> for Repr {
    fn from(value: Decimal) -> Self {
        Repr::Decimal(value)
    }
}

impl From<Text> for Repr {
    fn from(value: Text) -> Self {
        Repr::Text(value)
    }
}

impl From<List<Repr>> for Repr {
    fn from(value: List<Repr>) -> Self {
        Repr::List(value)
    }
}

impl From<Map<Repr>> for Repr {
    fn from(value: Map<Repr>) -> Self {
        Repr::Map(value)
    }
}

impl From<Tree<Repr>> for Repr {
    fn from(value: Tree<Repr>) -> Self {
        Repr::Tree(value)
    }
}

impl From<KeyValue<Repr>> for Repr {
    fn from(value: KeyValue<Repr>) -> Self {
        Repr::KeyValue(Box::new(value))
    }
}

impl ParseRepr for Repr {
    fn as_text(&self) -> Option<&str> {
        match self {
            Repr::Text(text) => Some(text.as_str()),
            _ => None,
        }
    }
}

impl FromStr for Repr {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse(s)
    }
}

impl FmtRepr for Repr {
    fn fmt(&self, options: FmtOptions, f: &mut dyn std::fmt::Write) -> std::fmt::Result {
        match self {
            Repr::Bit(value) => FmtRepr::fmt(value, options, f),
            Repr::Int(value) => FmtRepr::fmt(value, options, f),
            Repr::Decimal(value) => FmtRepr::fmt(value, options, f),
            Repr::Text(value) => FmtRepr::fmt(value, options, f),
            Repr::List(value) => FmtRepr::fmt(value, options, f),
            Repr::Map(value) => FmtRepr::fmt(value, options, f),
            Repr::Tree(value) => FmtRepr::fmt(value, options, f),
            Repr::KeyValue(value) => FmtRepr::fmt(value.as_ref(), options, f),
        }
    }

    fn get_type(&self) -> ReprType {
        match self {
            Repr::Bit(_) => ReprType::Bit,
            Repr::Int(_) => ReprType::Int,
            Repr::Decimal(_) => ReprType::Decimal,
            Repr::Text(value) => {
                if value.is_lean() {
                    ReprType::LeanText
                } else {
                    ReprType::Text
                }
            },
            Repr::List(value) => {
                if value.is_tuple() {
                    ReprType::Tuple
                } else {
                    ReprType::List
                }
            },
            Repr::Map(_) => ReprType::Map,
            Repr::Tree(_) => ReprType::Tree,
            Repr::KeyValue(_) => ReprType::KeyValue,
        }
    }

    fn is_unit(&self) -> bool {
        matches!(self, Repr::Bit(bit) if bit.is_empty())
    }
}

impl Display for Repr {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        FmtRepr::fmt(self, FmtOptions::from(&*f), f)
    }
}

impl Debug for Repr {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        FmtRepr::fmt(self, FmtOptions::from(&*f), f)
    }
}
