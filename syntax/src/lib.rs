//! Air syntax values, parser and formatter.
//!
//! ```
//! use airlang_syntax::Repr;
//!
//! let value: Repr = "a b c".parse().unwrap();
//! assert_eq!(format!("{value}"), "a b c");
//!
//! let lean_text: Repr = "a".parse().unwrap();
//! let text: Repr = "'a'".parse().unwrap();
//! assert_ne!(lean_text, text);
//! assert_eq!(lean_text, "_'a'".parse().unwrap());
//! ```

pub use self::error::ParseError;
pub use self::generator::FmtOptions;
pub use self::generator::FmtRepr;
pub use self::generator::ReprType;
pub use self::parser::ParseRepr;
pub use self::parser::parse;
pub use self::parser::parse_with;
pub use self::repr::Repr;
pub use self::schema::SchemaError;
pub use self::schema::SchemaSet;
pub use self::type_::Bit;
pub use self::type_::Decimal;
pub use self::type_::Int;
pub use self::type_::KeyValue;
pub use self::type_::List;
pub use self::type_::Map;
pub use self::type_::Text;
pub use self::type_::Tree;

mod error;
mod generator;
mod lexicon;
mod parser;
mod repr;
pub mod schema;
mod type_;
