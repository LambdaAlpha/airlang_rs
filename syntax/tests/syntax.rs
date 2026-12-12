use airlang_syntax::Bit;
use airlang_syntax::Decimal;
use airlang_syntax::FmtOptions;
use airlang_syntax::FmtRepr;
use airlang_syntax::Int;
use airlang_syntax::Map;
use airlang_syntax::ParseRepr;
use airlang_syntax::Repr;
use airlang_syntax::SchemaError;
use airlang_syntax::SchemaSet;
use airlang_syntax::Tree;

fn parse(src: &str) -> Repr {
    src.parse().unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
}

fn parse_err(src: &str) {
    if let Ok(value) = src.parse::<Repr>() {
        panic!("`{src}` should not parse, got {value}");
    }
}

fn fmt(repr: &Repr, options: FmtOptions) -> String {
    let mut out = String::new();
    repr.fmt(options, &mut out).unwrap();
    out
}

fn bit(text: &str) -> Repr {
    Repr::Bit(Bit::from_binary(text).unwrap())
}

fn hex_bit(text: &str) -> Repr {
    Repr::Bit(Bit::from_hex(text).unwrap())
}

fn int(text: &str, radix: u32) -> Repr {
    Repr::Int(Int::from_str_radix(text, radix).unwrap())
}

fn decimal(significand: &str, scale: i64) -> Repr {
    let significand = Int::from_str_radix(significand, 10).unwrap().into_bigint();
    Repr::Decimal(Decimal::from_bigint_scale(significand, scale))
}

fn text(value: &str) -> Repr {
    Repr::text(value)
}

fn schema_text(value: Repr) -> Result<String, SchemaError> {
    value.as_text().map(str::to_owned).ok_or_else(|| SchemaError::new("expected text"))
}

fn lean_text(value: &str) -> Repr {
    Repr::lean_text(value)
}

fn list(items: Vec<Repr>) -> Repr {
    Repr::list(items)
}

fn tuple(items: Vec<Repr>) -> Repr {
    Repr::tuple(items)
}

fn map(entries: Vec<(&str, Repr)>) -> Repr {
    let mut result = Map::new();
    for (key, value) in entries {
        assert!(result.insert(key, value), "duplicate test key {key}");
    }
    Repr::Map(result)
}

fn leaf(value: Repr) -> Box<Tree<Repr>> {
    Box::new(Tree::leaf(value))
}

fn tree(left: Option<Box<Tree<Repr>>>, root: Repr, right: Option<Box<Tree<Repr>>>) -> Repr {
    Repr::tree(left, root, right)
}

fn tree3(left: Repr, root: Repr, right: Repr) -> Repr {
    tree(Some(leaf(left)), root, Some(leaf(right)))
}

fn roundtrip(repr: &Repr) {
    let options = [
        FmtOptions::default(),
        FmtOptions { normalized: true, ..Default::default() },
        FmtOptions { compact: true, ..Default::default() },
        FmtOptions { pretty: true, ..Default::default() },
        FmtOptions { normalized: true, pretty: true, ..Default::default() },
        FmtOptions { compact: true, pretty: true, ..Default::default() },
    ];
    for option in options {
        let formatted = fmt(repr, option);
        let reparsed = formatted
            .parse::<Repr>()
            .unwrap_or_else(|e| panic!("reparse of `{formatted}` failed: {e}; options={option:?}"));
        assert_eq!(&reparsed, repr, "roundtrip failed for `{formatted}`; options={option:?}");
    }
}

#[test]
fn parse_bits() {
    assert_eq!(parse("."), Repr::Bit(Bit::new()));
    assert_eq!(parse("true"), Repr::Bit(Bit::from_bool(true)));
    assert_eq!(parse("false"), Repr::Bit(Bit::from_bool(false)));
    assert_eq!(parse("bit'01'"), bit("01"));
    assert_eq!(parse("bit'B101'"), bit("101"));
    assert_eq!(parse("bit'X1'"), hex_bit("1"));
    assert_eq!(parse("bit'X01'"), hex_bit("01"));
    assert_eq!(parse("bit<'X01'>"), hex_bit("01"));
    assert_eq!(parse("bit''"), bit(""));
    assert_ne!(bit("0"), bit("00"));
    parse_err("bit'02'");
    parse_err("bit'X1G'");
    parse_err("bit'X7F'");
}

#[test]
fn parse_ints() {
    assert_eq!(parse("123"), int("123", 10));
    assert_eq!(parse("0-123"), int("-123", 10));
    assert_eq!(parse("0X7f"), int("7f", 16));
    assert_eq!(parse("0-B1110"), int("-1110", 2));
    assert_eq!(parse("0-D123"), int("-123", 10));
    assert_eq!(parse("integer'-123'"), int("-123", 10));
    assert_eq!(parse("integer<'+D123'>"), int("123", 10));
    parse_err("0-0");
    parse_err("0+0");
    parse_err("123abc");
    parse_err("0Xg");
    parse_err("0X7F");
    parse_err("0B102");
}

#[test]
fn parse_decimals() {
    assert_eq!(parse("12.3"), decimal("123", 1));
    assert_eq!(parse("0-12.3"), decimal("-123", 1));
    assert_eq!(parse("0-E-12*3.456"), decimal("-3456", 15));
    assert_eq!(parse("decimal'-12.3'"), decimal("-123", 1));
    assert_eq!(parse("decimal<'+E0*1.23'>"), decimal("123", 2));
    parse_err("0-0.0");
    parse_err("0E");
    parse_err("0-E-12*0.1");
}

#[test]
fn parse_texts() {
    assert_eq!(parse("'abc'"), text("abc"));
    assert_eq!(parse("\"abc\""), lean_text("\"abc\""));
    assert_eq!(parse("'\"abc\"'"), text("\"abc\""));
    assert_eq!(parse("_'abc'"), lean_text("abc"));
    assert_eq!(parse("_<'abc'>"), lean_text("abc"));
    assert_eq!(parse("_'[x]'"), lean_text("[x]"));
    assert_ne!(parse("'abc'"), lean_text("abc"));
    assert_eq!(parse("''#20''"), text(" "));
    assert_eq!(parse("''#3f''"), text("?"));
    assert_eq!(parse("''#61#62''"), text("ab"));
    assert_eq!(parse("''#1f701''"), text("🜁"));
    assert_eq!(parse("'a'#20'b'"), text("a b"));
    assert_eq!(parse("'a'|\n'b'"), text("a\nb"));
    assert_eq!(parse("'a'/\r\n'b'"), text("a\r\nb"));
    assert_eq!(parse("'a'_\n  'b'"), text("ab"));
    assert_eq!(parse("'<a>'"), text("<a>"));
    assert_eq!(parse("'中文'"), text("中文"));
    assert_eq!(parse("'>'"), text(">"));
    assert_eq!(parse("'!<some>'"), text("!<some>"));
    assert_eq!(parse("'a^b'"), text("a^b"));
    assert_eq!(parse("bit\"01\""), lean_text("bit\"01\""));
    assert_eq!(parse("\"\""), lean_text("\"\""));
    assert_eq!(parse("a\"b"), lean_text("a\"b"));
    parse_err("_'中文'");
    parse_err("'a\nb'");
    parse_err("'unterminated");
}

#[test]
fn parse_text_quote_indicator() {
    assert_eq!(parse("'a'^'b'"), text("a'b"));
    assert_eq!(parse("'a'^^'b'"), text("a''b"));
    assert_eq!(parse("'a'^_''"), text("a'"));
    assert_eq!(parse("'a'^!comment\n'b'"), text("a'b"));
    assert_eq!(parse("'a'^#20''"), text("a' "));
    assert_eq!(parse("'a'^|\n'b'"), text("a'\nb"));
    assert_eq!(parse("'a'^/\r\n'b'"), text("a'\r\nb"));
    assert_eq!(parse("'a'^_'b'"), text("a'b"));
    assert_eq!(parse("'a'^^_''"), text("a''"));
    assert_eq!(parse("'a'|/'b'"), text("a\n\r\nb"));
    assert_eq!(parse("'a'^_#27'b'"), text("a''b"));
    assert_eq!(parse("'a'_'b'"), text("ab"));
    assert_eq!(parse("'a'____'b'"), text("ab"));
    assert_eq!(parse("'a'#20\n  'b'"), text("a b"));
    assert_eq!(parse("'a'#20\r\n\t'b'"), text("a b"));
    assert_eq!(parse("'a'#20^/\n'b'"), text("a '\r\nb"));
    parse_err("'a'^");
    parse_err("'a'^^");
    parse_err("'a'^x");
    parse_err("'a'^\"");
    parse_err("'a'#20");
    parse_err("'a'|");
    parse_err("'a'_");
    parse_err("'a'#");
    parse_err("'a'#1F''");
    parse_err("'a'#110000");
    parse_err("'a'#d800");
    parse_err("'a'#20 'b'");
    parse_err("'a'#20\n^'b'");
    parse_err("'a'#20\n");
    parse_err("'a'_\n");
    parse_err("'a'| \n");
    parse_err("'a'#1F''");
    parse_err("''[sp]");
    parse_err("^'a'");
}

#[test]
fn format_text_quotes() {
    assert_eq!(format!("{}", text("a'b")), "'a'^'b'");
    assert_eq!(format!("{}", text("a'")), "'a'^''");
    assert_eq!(format!("{}", text("'")), "''^''");
    assert_eq!(format!("{}", text("''")), "''^^''");
    assert_eq!(format!("{}", text("a\"b")), "'a\"b'");
    assert_eq!(format!("{}", text("\u{0}")), "''#0''");
    assert_eq!(format!("{}", text("\n")), "''#a''");
    assert_eq!(format!("{}", text("a\nb")), "'a'#a'b'");
}

#[test]
fn parse_text_comments() {
    assert_eq!(parse("'a'!some\n'b'"), text("ab"));
    assert_eq!(parse("'a'!\n'b'"), text("ab"));
    assert_eq!(parse("'a'!x<y!z\n'b'"), text("ab"));
    assert_eq!(parse("'a'!this is a comment, `'` is allowed\n'b'"), text("ab"));
    assert_eq!(parse("'a'!it's allowed\n'b'"), text("ab"));
    assert_eq!(parse("'a'!one\n'b'!two\n'c'"), text("abc"));
    assert_eq!(parse("'a'!comment\n  \t'b'"), text("ab"));
    assert_eq!(parse("'a'!comment\r\n\t'b'"), text("ab"));
    assert_eq!(parse("'a'^!comment\n'b'"), text("a'b"));
    assert_eq!(parse("'a'#20!comment\n'b'"), text("a b"));
    assert_eq!(parse("'a'^_#20!comment\n''#21''"), text("a' !"));
    assert_eq!(format!("{}", parse("'a'!comment\n'b'")), "'ab'");
    assert_eq!(parse("!\"comment\""), lean_text("!\"comment\""));
    let error = "'a'!comment".parse::<Repr>().unwrap_err();
    assert_eq!(error.offset(), "'a'!comment".len());
    assert_eq!((error.line(), error.column()), (1, 12));
    parse_err("'a'!");
    parse_err("'a'!comment\n");
    parse_err("'a'!comment\r");
    parse_err("'a'!comment\r'b'");
    parse_err("'a'!comment\n#20'b'");
    parse_err("'a'!one\n!two\n'b'");
    parse_err("'a'_\n!comment\n'b'");
    parse_err("'a'^ !comment\n'b'");
    parse_err("'a'!comment\n  ");
    parse_err("'a'!comment\n  \r\n'b'");
    parse_err("'a'!comment\n  'b");
    parse_err("'a'!'some'");
    parse_err("'a'!'some'\n");
    parse_err("!\"comment\" a");
    parse_err("'a'(comment)");
}

#[test]
fn parse_lists_and_tuples() {
    assert_eq!(parse("[]"), list(vec![]));
    assert_eq!(parse("()"), tuple(vec![]));
    assert_eq!(parse("[a, b]"), list(vec![lean_text("a"), lean_text("b")]));
    assert_eq!(parse("(a, b)"), tuple(vec![lean_text("a"), lean_text("b")]));
    assert_eq!(parse("(a)"), tuple(vec![lean_text("a")]));
    assert_eq!(parse("(a,)"), tuple(vec![lean_text("a")]));
    assert_eq!(parse("[a b c]"), list(vec![tree3(lean_text("a"), lean_text("b"), lean_text("c"))]));
    assert_eq!(
        parse("(a b c)"),
        tuple(vec![tree3(lean_text("a"), lean_text("b"), lean_text("c"))])
    );
    assert_ne!(parse("(a)"), parse("[a]"));
    parse_err("[a b]");
    parse_err("[a");
}

#[test]
fn parse_maps() {
    assert_eq!(parse("{}"), map(vec![]));
    assert_eq!(parse("{a : 1}"), map(vec![("a", int("1", 10))]));
    assert_eq!(parse("{a: 1}"), map(vec![("a", int("1", 10))]));
    assert_eq!(parse("{'a': 1}"), map(vec![("a", int("1", 10))]));
    assert_eq!(parse("{a: b}"), map(vec![("a", lean_text("b"))]));
    assert_eq!(parse("{'a': b}"), map(vec![("a", lean_text("b"))]));
    assert_eq!(parse("{a: ![] b}"), map(vec![("a", lean_text("b"))]));
    assert_eq!(parse("{a ![]: b}"), map(vec![("a", lean_text("b"))]));
    assert_eq!(parse("{'a:b': c}"), map(vec![("a:b", lean_text("c"))]));
    assert_eq!(parse("{'a'|\n'b': c}"), map(vec![("a\nb", lean_text("c"))]));
    assert_eq!(parse("{a : 1, b : 2}"), map(vec![("a", int("1", 10)), ("b", int("2", 10))]));
    assert_eq!(parse("{a : 1, b : 2,}"), map(vec![("a", int("1", 10)), ("b", int("2", 10))]));
    assert_eq!(parse("{a, b : c}"), map(vec![("a", Repr::Bit(Bit::new())), ("b", lean_text("c"))]));
    assert_eq!(
        parse("{a, b}"),
        map(vec![("a", Repr::Bit(Bit::new())), ("b", Repr::Bit(Bit::new()))])
    );
    assert_eq!(parse("{a : 1, b}"), map(vec![("a", int("1", 10)), ("b", Repr::Bit(Bit::new()))]));
    assert_eq!(parse("{a: b, c: d}"), map(vec![("a", lean_text("b")), ("c", lean_text("d"))]));
    assert_eq!(
        parse("{a: [b: c]}"),
        map(vec![("a", list(vec![Repr::key_value("b", lean_text("c"))]))])
    );
    assert_eq!(parse("{'中文' : 1}"), map(vec![("中文", int("1", 10))]));
    assert_eq!(parse("{true : 1}"), map(vec![("true", int("1", 10))]));
    assert_eq!(parse("{123 : 1}"), map(vec![("123", int("1", 10))]));
    parse_err("{a : 1, a : 2}");
    parse_err("{a, a}");
    assert_eq!(parse("{a}"), map(vec![("a", Repr::Bit(Bit::new()))]));
    parse_err("{a :1}");
    parse_err("{a:b}");
    parse_err("{'a':b}");
    parse_err("{a:![] b}");
    parse_err("{a ![]:b}");
    parse_err("{a: b,c: d}");
    parse_err("{a: b c: d}");
    assert_eq!(parse("{a: b : c}"), map(vec![("a", Repr::key_value("b", lean_text("c")))]));
    parse_err("{a: b c:(d) e}");
}

#[test]
fn parse_trees() {
    assert_eq!(parse("a b c"), tree3(lean_text("a"), lean_text("b"), lean_text("c")));
    assert_eq!(parse("_ a b"), tree(None, lean_text("a"), Some(leaf(lean_text("b")))));
    assert_eq!(parse("a b _"), tree(Some(leaf(lean_text("a"))), lean_text("b"), None));
    assert_eq!(
        parse("a b c d e"),
        tree(
            Some(leaf(lean_text("a"))),
            lean_text("b"),
            Some(Box::new(Tree::new(
                Some(Box::new(Tree::leaf(lean_text("c")))),
                lean_text("d"),
                Some(Box::new(Tree::leaf(lean_text("e")))),
            ))),
        )
    );
    assert_eq!(parse("<a> d e"), parse("a d e"));
    assert_eq!(
        parse("_ <a b c> d"),
        tree(
            None,
            tree3(lean_text("a"), lean_text("b"), lean_text("c")),
            Some(leaf(lean_text("d")))
        )
    );
    assert_eq!(parse("<a b c> d e"), parse("<a b c> d e"));
    parse_err("_");
    parse_err("a b");
    parse_err("a _ b");
    parse_err("_ a _");
    parse_err("<>");
    parse_err("<a b>");
}

#[test]
fn parse_container_merge() {
    assert_eq!(parse("[a][b]"), list(vec![lean_text("a"), list(vec![lean_text("b")])]));
    assert_eq!(parse("(a)(b)"), tuple(vec![lean_text("a"), tuple(vec![lean_text("b")])]));
    assert_eq!(
        parse("{a}[b]"),
        map(vec![("a", Repr::Bit(Bit::new())), ("", list(vec![lean_text("b")]))])
    );
    assert_eq!(
        parse("[a][b][c]"),
        list(vec![lean_text("a"), list(vec![lean_text("b"), list(vec![lean_text("c")])])])
    );
    assert_eq!(parse("[a][, b]"), list(vec![lean_text("a"), list(vec![lean_text("b")])]));
}

#[test]
fn parse_comments() {
    assert_eq!(parse("![] a"), lean_text("a"));
    assert_eq!(parse("!<a b c> d"), lean_text("d"));
    assert_eq!(parse("!() a"), lean_text("a"));
    parse_err("!\"comment\" a");
    assert_eq!(parse("!'' a"), lean_text("a"));
    assert_eq!(parse("a ![] b c"), parse("a b c"));
    assert_eq!(parse("!"), lean_text("!"));
    assert_eq!(parse("!a"), lean_text("!a"));
    parse_err("!<a b> d");
    parse_err("!<> d");
}

#[test]
fn parse_groups_and_prefixes() {
    assert_eq!(parse("<a>"), lean_text("a"));
    assert_eq!(parse("<a b c>"), tree3(lean_text("a"), lean_text("b"), lean_text("c")));
    parse_err("<>");
    parse_err("<a b>");
    parse_err("f<a>");
    parse_err("bit(a)");
}

#[test]
fn parse_no_comma_forms() {
    assert_eq!(parse("(,)"), tuple(vec![]));
    assert_eq!(parse("[,]"), list(vec![]));
    assert_eq!(parse("{,}"), map(vec![]));
    assert_eq!(parse("(, 1 2 3)"), tuple(vec![int("1", 10), int("2", 10), int("3", 10)]));
    assert_eq!(parse("[, a b c]"), list(vec![lean_text("a"), lean_text("b"), lean_text("c")]));
    assert_eq!(parse("{, a 1 b 2}"), map(vec![("a", int("1", 10)), ("b", int("2", 10))]));
    assert_eq!(
        parse("{, a <b c d>}"),
        map(vec![("a", tree3(lean_text("b"), lean_text("c"), lean_text("d")))])
    );
    assert_eq!(parse("(, ![] 1 2)"), tuple(vec![int("1", 10), int("2", 10)]));
    parse_err("(,1 2 3)");
    parse_err("(, ![]1 2)");
    parse_err("(, 1, 2)");
    parse_err("{, a}");
    parse_err("{, a, 1}");
    parse_err("_()");
    assert_eq!(parse("#"), lean_text("#"));
    parse_err("#(1 2 3)");
    assert_eq!(format!("{}", parse("(, 1 2 3)")), "(1, 2, 3)");
    assert_eq!(format!("{}", parse("[, a b]")), "[a, b]");
}

#[test]
fn bare_word_contexts() {
    assert_eq!(parse("a-b"), lean_text("a-b"));
    assert_eq!(parse("a?"), lean_text("a?"));
    assert_eq!(parse("!"), lean_text("!"));
    assert_eq!(parse("?"), lean_text("?"));
    parse_err("a:b");
    parse_err(":");
    parse_err(":a");
    parse_err("a:");
    assert_eq!(parse("{true: 1}"), map(vec![("true", int("1", 10))]));
    assert_eq!(parse("{false: 1}"), map(vec![("false", int("1", 10))]));
    assert_eq!(parse("{_: 1}"), map(vec![("_", int("1", 10))]));
    assert_eq!(parse("{.: 1}"), map(vec![(".", int("1", 10))]));
    parse_err("中");

    assert_eq!(
        parse("(, _ . true false)"),
        tuple(vec![
            lean_text("_"),
            Repr::Bit(Bit::new()),
            Repr::Bit(Bit::from_bool(true)),
            Repr::Bit(Bit::from_bool(false)),
        ])
    );
    parse_err("(, :)");
    parse_err("(, a:b 1)");
    assert_eq!(parse("[, _]"), list(vec![lean_text("_")]));
    parse_err("(, 123abc)");

    assert_eq!(parse("{, _ 1}"), map(vec![("_", int("1", 10))]));
    assert_eq!(parse("{, a _}"), map(vec![("a", lean_text("_"))]));
    assert_eq!(parse("{, true 1}"), map(vec![("true", int("1", 10))]));
    assert_eq!(parse("{, . 1}"), map(vec![(".", int("1", 10))]));
    assert_eq!(parse("{, 123 1}"), map(vec![("123", int("1", 10))]));
    parse_err("{, a:b 1}");
    parse_err("{, : 1}");
    parse_err("{, a b:c}");
}

#[test]
fn parse_schemas() {
    let mut schemas = SchemaSet::<Repr>::default();
    schemas.schema("twice", |value: Repr| Ok(Repr::list(vec![value.clone(), value])));
    schemas.schema("up", |value: Repr| Ok(Repr::lean_text(schema_text(value)?.to_uppercase())));
    schemas.schema("fail", |_value: Repr| Err(SchemaError::new("value failed")));
    schemas.schema("fail_text", |_value: Repr| Err(SchemaError::new("text failed")));

    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("twice<[a]>", &schemas).unwrap(),
        list(vec![list(vec![lean_text("a")]), list(vec![lean_text("a")])])
    );
    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("twice('a', 'b')", &schemas).unwrap(),
        list(vec![tuple(vec![text("a"), text("b")]), tuple(vec![text("a"), text("b")])])
    );
    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("up'abc'", &schemas).unwrap(),
        lean_text("ABC")
    );
    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("up<'abc'>", &schemas).unwrap(),
        lean_text("ABC")
    );
    airlang_syntax::parse_with::<Repr, _>("nope<a>", &schemas).unwrap_err();

    let error = airlang_syntax::parse_with::<Repr, _>("fail<a>", &schemas).unwrap_err();
    assert!(error.message().contains("value failed"), "{}", error.message());
    assert_eq!((error.line(), error.column()), (1, 1));
    assert_eq!(error.source(), "fail<a>");
    let error = airlang_syntax::parse_with::<Repr, _>("fail_text'x'", &schemas).unwrap_err();
    assert!(error.message().contains("text failed"), "{}", error.message());
}

#[test]
fn schema_set_defaults() {
    let schemas = SchemaSet::<Repr>::default();
    assert_eq!(airlang_syntax::parse_with::<Repr, _>("bit'01'", &schemas).unwrap(), bit("01"));
    let empty = SchemaSet::<Repr>::new();
    airlang_syntax::parse_with::<Repr, _>("bit'01'", &empty).unwrap_err();
}

#[test]
fn schema_set_words() {
    let mut schemas = SchemaSet::<Repr>::default();
    schemas.keyword("nil", |_| Ok(Repr::Bit(Bit::new())));
    schemas.first('$', |word| Ok(Repr::lean_text(word.to_uppercase())));

    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("nil", &schemas).unwrap(),
        Repr::Bit(Bit::new())
    );
    assert_eq!(airlang_syntax::parse_with::<Repr, _>("$x", &schemas).unwrap(), lean_text("$X"));
}

#[test]
fn schema_set_from_builtins() {
    use airlang_syntax::schema::builtin_bit;
    use airlang_syntax::schema::builtin_number;
    use airlang_syntax::schema::builtin_true;
    use airlang_syntax::schema::builtin_unit;

    let mut schemas = SchemaSet::<Repr>::new();
    schemas.schema("bit", builtin_bit::<Repr>);
    for first in '0' ..= '9' {
        schemas.first(first, builtin_number::<Repr>);
    }
    schemas.keyword(".", builtin_unit::<Repr>);
    schemas.keyword("true", builtin_true::<Repr>);

    let parse = |src| airlang_syntax::parse_with::<Repr, _>(src, &schemas).unwrap();
    assert_eq!(parse("bit'01'"), bit("01"));
    assert_eq!(parse("123"), int("123", 10));
    assert_eq!(parse("."), Repr::Bit(Bit::new()));
    assert_eq!(parse("true"), Repr::Bit(Bit::from_bool(true)));
    assert_eq!(parse("false"), lean_text("false"));
}

#[test]
#[should_panic(expected = "invalid first-character schema")]
fn first_schema_rejects_letter() {
    SchemaSet::<Repr>::new().first('a', |_| Ok(lean_text("x")));
}

#[test]
#[should_panic(expected = "invalid first-character schema")]
fn first_schema_rejects_delimiter() {
    SchemaSet::<Repr>::new().first(' ', |_| Ok(lean_text("x")));
}

#[test]
#[should_panic(expected = "invalid first-character schema")]
fn first_schema_rejects_non_ascii() {
    SchemaSet::<Repr>::new().first('中', |_| Ok(lean_text("x")));
}

#[test]
fn parse_schema_no_comma_forms() {
    let mut schemas = SchemaSet::<Repr>::default();
    schemas.schema("same", |value: Repr| Ok(value));
    schemas.schema("wrap", |value: Repr| Ok(Repr::list(vec![value])));
    schemas.schema("up", |value: Repr| Ok(Repr::lean_text(schema_text(value)?.to_uppercase())));
    let parse_ext = |src: &str| {
        airlang_syntax::parse_with::<Repr, _>(src, &schemas)
            .unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
    };
    let parse_ext_err = |src: &str| {
        if let Ok(value) = airlang_syntax::parse_with::<Repr, _>(src, &schemas) {
            panic!("`{src}` should not parse, got {value}");
        }
    };

    assert_eq!(parse_ext("same(, 1 2 3)"), parse_ext("same<(, 1 2 3)>"));
    assert_eq!(parse_ext("same(, 1 2 3)"), tuple(vec![int("1", 10), int("2", 10), int("3", 10)]));
    assert_eq!(parse_ext("same[, a b]"), list(vec![lean_text("a"), lean_text("b")]));
    assert_eq!(parse_ext("same{, a 1}"), map(vec![("a", int("1", 10))]));
    assert_eq!(parse_ext("same(,)"), tuple(vec![]));
    assert_eq!(parse_ext("same(, _)"), tuple(vec![lean_text("_")]));
    assert_eq!(parse_ext("same{, a _}"), map(vec![("a", lean_text("_"))]));
    assert_eq!(parse_ext("same_"), lean_text("same_"));
    assert_eq!(parse_ext("wrap(, a b)"), list(vec![tuple(vec![lean_text("a"), lean_text("b")])]));
    assert_eq!(
        parse_ext("same(, a same(, b))"),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("b")])])
    );
    assert_eq!(parse_ext("same(, ![] a)"), tuple(vec![lean_text("a")]));

    parse_ext_err("same(,1 2 3)");
    parse_ext_err("same(, ![]1 2)");
    parse_ext_err("same(, 1, 2)");
    parse_ext_err("same(, 1; 2 3)");
    assert_eq!(parse_ext("same(, a)[b]"), tuple(vec![lean_text("a"), list(vec![lean_text("b")])]));
    assert_eq!(parse_ext("same(, a)'b'"), tuple(vec![lean_text("a"), text("b")]));
    assert_eq!(
        parse_ext("same(, a)<b c d>"),
        tuple(vec![lean_text("a"), tree3(lean_text("b"), lean_text("c"), lean_text("d"))])
    );
    assert_eq!(
        parse_ext("same(, a)same(, b)"),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("b")])])
    );
    assert_eq!(parse_ext("(, a)[b]"), tuple(vec![lean_text("a"), list(vec![lean_text("b")])]));

    parse_ext_err("same_(1 2 3)");
    parse_ext_err("same_'x'");
    parse_ext_err("_(, 1 2)");
    parse_ext_err("up(, 1 2)");
    parse_ext_err("nope(, 1 2)");
}

#[test]
fn formatting_roundtrip() {
    let cases = [
        parse("."),
        parse("true"),
        parse("bit'0101'"),
        parse("bit'X01'"),
        parse("123"),
        parse("0-123"),
        parse("12.3"),
        parse("0-E-12*3.456"),
        parse("'abc'"),
        parse("'中文'"),
        parse("'a'|\n'b'"),
        parse("'a'^'b'"),
        parse("'a'^''"),
        parse("''^''"),
        parse("'a'^|\n'b'"),
        parse("'a'^/\r\n'b'"),
        parse("'a'^#20''"),
        parse("_'[x]'"),
        parse("[]"),
        parse("[a, b]"),
        parse("[a b c]"),
        parse("(a)"),
        parse("{a : 1}"),
        parse("{a: 1}"),
        parse("{'a': b}"),
        parse("{'a:b' : c}"),
        parse("{a, b : c}"),
        parse("{a: [b: c]}"),
        parse("a b c"),
        parse("a b c: d"),
        parse("a: b: c"),
        parse("{a: b: c}"),
        parse("_ a b"),
        parse("a b _"),
        parse("a b c d e"),
        parse("<a b c> d e"),
        parse("_ <a b c> d"),
        parse("[a][b][c]"),
        parse("(, 1 2 3)"),
        parse("(, _ . true false)"),
        parse("{, a <b c d>}"),
        parse("{, a b}"),
        parse("{, a _}"),
    ];
    for repr in cases {
        roundtrip(&repr);
    }
}

#[test]
fn formatting_modes() {
    let value = parse("(bit'01', _'x', {a : 1})");
    let ordinary = fmt(&value, FmtOptions::default());
    let normalized = fmt(&value, FmtOptions { normalized: true, ..Default::default() });
    let compact = fmt(&value, FmtOptions { compact: true, ..Default::default() });
    assert!(!normalized.contains('\n'));
    assert!(!compact.contains('\n'));
    assert!(ordinary.contains("bit'01'"));
    assert!(normalized.contains("bit<'B01'>"));
    assert!(normalized.contains("_'x'"));
    assert!(compact.contains("bit<'B01'>"));

    let map = parse("{a, b : c}");
    assert_eq!(fmt(&map, FmtOptions::default()), "{a, b : c}");
    assert!(fmt(&map, FmtOptions { normalized: true, ..Default::default() }).contains(" : "));
}

#[test]
fn error_offset_is_structured() {
    let error = "a b".parse::<Repr>().unwrap_err();
    assert_eq!(error.offset(), 3);
    assert_eq!(error.line(), 1);
    assert_eq!(error.column(), 4);
    assert_eq!(error.source(), "a b");
    assert!(!error.message().is_empty());

    let error = "bit'02'".parse::<Repr>().unwrap_err();
    assert_eq!(error.offset(), 0);
    assert_eq!((error.line(), error.column()), (1, 1));
    assert_eq!(error.source(), "bit'02'");
    assert!(error.message().contains("bit"));
}

#[test]
fn error_location_and_diagram() {
    let error = "a b\nc ]".parse::<Repr>().unwrap_err();
    assert_eq!(error.offset(), 6);
    assert_eq!(error.line(), 2);
    assert_eq!(error.column(), 3);
    assert_eq!(error.source(), "c ]");
    assert_eq!(
        format!("{error}"),
        "parse error: expected a form\n  --> line 2, column 3\n   |\n 2 | c ]\n   |   ^"
    );

    let error = "a b\r\nc ]".parse::<Repr>().unwrap_err();
    assert_eq!((error.line(), error.column()), (2, 3));
    assert_eq!(error.source(), "c ]");

    let error = "'ααααα' ]".parse::<Repr>().unwrap_err();
    assert_eq!((error.line(), error.column()), (1, 9));
    assert_eq!(error.source(), "'ααααα' ]");

    let error = "\ta ]".parse::<Repr>().unwrap_err();
    assert_eq!((error.line(), error.column()), (1, 4));
    assert_eq!(error.source(), "\ta ]");
    assert!(format!("{error}").contains("|     a ]\n   |       ^"));

    let error = "a b\n".parse::<Repr>().unwrap_err();
    assert_eq!((error.line(), error.column()), (2, 1));
    assert_eq!(error.source(), "");
}

#[test]
fn error_source_is_truncated() {
    let src = format!("{} ] {}", "a".repeat(300), "b".repeat(100));
    let error = src.parse::<Repr>().unwrap_err();
    assert_eq!((error.line(), error.column()), (1, 302));
    let source: Vec<char> = error.source().chars().collect();
    assert_eq!(source.len(), 129);
    assert_eq!(source[0], 'a');
    assert_eq!(source[64], ']');
    assert_eq!(source[128], 'b');

    let display = format!("{error}");
    assert_eq!(display.matches("...").count(), 2);
    assert!(display.contains("^"));
}
