use airlang_syntax::Bit;
use airlang_syntax::FmtOptions;
use airlang_syntax::FmtRepr;
use airlang_syntax::Int;
use airlang_syntax::Map;
use airlang_syntax::ParseRepr;
use airlang_syntax::Repr;
use airlang_syntax::ReprType;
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

fn lean_text(value: &str) -> Repr {
    Repr::lean_text(value)
}

fn text(value: &str) -> Repr {
    Repr::text(value)
}

fn schema_text(value: Repr) -> Result<String, SchemaError> {
    value.as_text().map(str::to_owned).ok_or_else(|| SchemaError::new("expected text"))
}

fn int(value: i64) -> Repr {
    Repr::Int(Int::from(value))
}

fn map(entries: Vec<(&str, Repr)>) -> Repr {
    let mut result = Map::new();
    for (key, value) in entries {
        assert!(result.insert(key, value), "duplicate test key {key}");
    }
    Repr::Map(result)
}

fn list(items: Vec<Repr>) -> Repr {
    Repr::list(items)
}

fn tuple(items: Vec<Repr>) -> Repr {
    Repr::tuple(items)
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

#[test]
fn decimal_edges() {
    for src in [
        "0.0",
        "0.000",
        "12.",
        "12.30",
        "0-0.5",
        "0+0.5",
        "0E0*1.0",
        "0+E0*1.0",
        "0-E0*1.0",
        "0-E-12*3.456",
        "decimal'12.30'",
        "decimal<'-E0*1.0'>",
        "decimal<'E0*0.'>",
    ] {
        let value = parse(src);
        assert_eq!(value.get_type(), ReprType::Decimal, "{src}");
        roundtrip(&value);
    }
    parse_err("decimal'123'");
    parse_err("integer'12.3'");
    parse_err("0-0.0");
    parse_err("0+0");
}

#[test]
fn bit_edges() {
    for src in [
        ".",
        "true",
        "false",
        "bit''",
        "bit'B'",
        "bit'X'",
        "bit'0'",
        "bit'B0'",
        "bit'X0'",
        "bit'X00'",
        "bit'B101'",
        "bit<'B'>",
        "bit<'B1'>",
    ] {
        let value = parse(src);
        assert_eq!(value.get_type(), ReprType::Bit, "{src}");
        roundtrip(&value);
    }
    assert_eq!(parse("bit'X0'"), parse("bit'0000'"));
    assert_eq!(parse("bit'X00'"), parse("bit'00000000'"));
    assert_ne!(parse("bit'B0'"), parse("bit'B00'"));
}

#[test]
fn text_edges() {
    let all_ascii: String = (0u8 ..= 127).map(char::from).collect();
    for value in [
        text(""),
        text(" "),
        text("'"),
        text("\""),
        text("'\""),
        text("\n"),
        text("\r\n"),
        text("\r"),
        text("a\n"),
        text("a\r\nb\n"),
        text("a\tb"),
        text("a b"),
        lean_text(""),
        lean_text(" "),
        lean_text("'"),
        lean_text("\""),
        lean_text("()[]{}<>"),
        lean_text("!?:;.,"),
        lean_text("123"),
        lean_text("true"),
        lean_text("key"),
        text("中文🜁"),
        text(&all_ascii),
    ] {
        roundtrip(&value);
    }
    parse_err("_'中文'");
    parse_err("_'\u{7f}'");
    parse_err("'a\nb'");
}

#[test]
fn map_key_edges() {
    let keys = [
        "", " ", "'", "\"", "a b", "a'b", "a\"b", "a^b", "()[]{}<>", "!?:;.,", "123", "true", "_",
        ".", "中文", "a\nb", "a\tb",
    ];
    for key_text in keys {
        let expected = map(vec![(key_text, int(1))]);
        let source = format!("{{{} : 1}}", quote_key(key_text));
        assert_eq!(parse(&source), expected, "key `{key_text}`");
        roundtrip(&expected);
    }
    assert_eq!(parse("{true : 1}"), map(vec![("true", int(1))]));
    assert_eq!(parse("{123 : 1}"), map(vec![("123", int(1))]));
    assert_eq!(parse("{_ : 1}"), map(vec![("_", int(1))]));
    assert_eq!(parse("{. : 1}"), map(vec![(".", int(1))]));
    assert_eq!(parse("{! : 1}"), map(vec![("!", int(1))]));
    assert_eq!(parse("{? : 1}"), map(vec![("?", int(1))]));
    assert_eq!(
        parse("{'a', b : c}"),
        map(vec![("a", Repr::Bit(Bit::new())), ("b", lean_text("c"))])
    );
    assert_eq!(parse("{'a'}"), map(vec![("a", Repr::Bit(Bit::new()))]));
    assert_eq!(
        parse("{a : 1, '' : 2, \"\" : 3}"),
        map(vec![("a", int(1)), ("", int(2)), ("\"\"", int(3))])
    );
}

fn quote_key(key_text: &str) -> String {
    let mut text = String::new();
    Repr::text(key_text).fmt(FmtOptions::default(), &mut text).unwrap();
    text
}

#[test]
fn map_value_edges() {
    assert_eq!(parse("{a : .}"), map(vec![("a", Repr::Bit(Bit::new()))]));
    assert_eq!(parse("{a}"), map(vec![("a", Repr::Bit(Bit::new()))]));
    assert_eq!(
        parse("{a : _ b c}"),
        map(vec![("a", tree(None, lean_text("b"), Some(leaf(lean_text("c")))))])
    );
    parse_err("{a : _}");
    roundtrip(&parse("{a : _ b c}"));
    assert_eq!(parse("{a : b : c}"), map(vec![("a", Repr::key_value("b", lean_text("c")))]));
    roundtrip(&parse("{a: [b: c]}"));
}

#[test]
fn sequence_edges() {
    assert_eq!(parse("a\r\nb\r\nc"), tree3(lean_text("a"), lean_text("b"), lean_text("c")));
    parse_err("a![]b c");
    assert_eq!(
        parse("[_ a b]"),
        list(vec![tree(None, lean_text("a"), Some(leaf(lean_text("b"))))])
    );
    assert_eq!(
        parse("[a b _]"),
        list(vec![tree(Some(leaf(lean_text("a"))), lean_text("b"), None)])
    );
    parse_err("[a![]b c]");
    roundtrip(&parse("[_ a b]"));
    roundtrip(&parse("[a b _]"));
    parse_err("a\rb");
    parse_err("[_]");
    parse_err("[]a");
    parse_err("a![]b");
    parse_err("[a![]b]");
    parse_err("'a'[b]");
    parse_err("<a>[b]");
    parse_err("bit'01'[a]");
    parse_err("_'x'[a]");
}

#[test]
fn prefix_edges() {
    parse_err("foo(a)");
    parse_err("foo<a>");
    parse_err("foo'x'");
    parse_err("123(a)");
    parse_err("true(a)");
    parse_err(".(a)");
    parse_err("bit(a)");
    parse_err("integer(a)");
    parse_err("_(a)");
    assert_eq!(parse("_'a'"), lean_text("a"));
    parse_err("_a'x'");

    assert_eq!(parse("bit< ![] '01' >"), parse("bit'01'"));
    assert_eq!(parse("_< ![] '[x]' >"), lean_text("[x]"));
    assert_eq!(parse("integer< ![] '-123' >"), int(-123));
    assert_eq!(parse("integer'D12'_'3'"), int(123));
    assert_eq!(parse("_'[x]'_'[y]'"), lean_text("[x][y]"));
    assert_eq!(parse("bit'01'_'10'"), parse("bit'0110'"));
}

#[test]
fn container_merge_edges() {
    for src in [
        "{a : 1}{b : 2}",
        "{}{}",
        "[]{}{}",
        "{a}[b][c]",
        "[a](, 1 2)",
        "(, 1 2)[, a]",
        "{, a 1}{, b 2}",
        "(a)(b)(c)",
    ] {
        let value = parse(src);
        roundtrip(&value);
    }
    parse_err("{'' : 1}{b}");
    roundtrip(&parse("{}{'' : 1}"));
}

#[test]
fn comments_edges() {
    assert_eq!(parse("!<'comment'> a"), lean_text("a"));
    assert_eq!(parse("a ![] b c"), parse("a b c"));
    parse_err("a![]b c");
    assert_eq!(parse("!{a : 1} a"), lean_text("a"));
    assert_eq!(parse("![a, b] a"), lean_text("a"));
    assert_eq!(parse("!<1> a b c"), parse("a b c"));
    assert_eq!(parse("[] !<1>"), list(vec![]));
    assert_eq!(parse("[![]]"), list(vec![]));
    assert_eq!(parse("![] a"), lean_text("a"));
    assert_eq!(parse("a !<x>"), lean_text("a"));
    assert_eq!(parse("[a !<x>]"), list(vec![lean_text("a")]));
    assert_eq!(parse("a !<x>; b c"), parse("a b c"));
    parse_err("[!<x>(a)]");
    parse_err("{a: !<x>b}");
    parse_err("a !<x>b");
    parse_err("!<x>(a)");
    parse_err("{a ![]:b}");
    parse_err("{a ![]:'b'}");
    parse_err("[]!<1>");
    parse_err("[]!<1> a b");
    parse_err("!<1>a b c");
    parse_err("![]a");
    parse_err("![]![]");
    parse_err("!<a b>");
    parse_err("!<>");
    parse_err("!a b");
}

#[test]
fn comment_boundaries() {
    assert_eq!(parse("[a ![]]"), list(vec![lean_text("a")]));
    assert_eq!(parse("[a, ![]]"), list(vec![lean_text("a")]));
    assert_eq!(parse("[![] a]"), list(vec![lean_text("a")]));
    assert_eq!(parse("{a ![]}"), map(vec![("a", Repr::Bit(Bit::new()))]));
    assert_eq!(parse("bit<'01' ![]>"), parse("bit'01'"));

    parse_err("[![]a]");
    parse_err("[a,![]]");
    parse_err("[a,![]b]");
    parse_err("bit< ![]'01' >");
    parse_err("bit<'01'![]>");
    parse_err("[]![]");
}

#[test]
fn delimiter_spacing() {
    assert_eq!(parse("[a, b]"), list(vec![lean_text("a"), lean_text("b")]));
    assert_eq!(parse("[a ![], b]"), list(vec![lean_text("a"), lean_text("b")]));
    assert_eq!(parse("[a, ![] b]"), list(vec![lean_text("a"), lean_text("b")]));
    parse_err("[a,b]");
    parse_err("[a ![],b]");
    parse_err("[a,![] b]");

    assert_eq!(parse("a; b c"), parse("a b c"));
    assert_eq!(parse("a ![]; b c"), parse("a b c"));
    assert_eq!(parse("a; ![] b c"), parse("a b c"));
    parse_err("a;b c");
    parse_err("a ![];b c");
    parse_err("a;![] b c");

    assert_eq!(parse("<a> b c"), parse("a b c"));
    assert_eq!(parse("<a> ![]"), lean_text("a"));
    assert_eq!(parse("<a ![]>"), lean_text("a"));
    parse_err("<a>1 c");
    parse_err("<a>![]");
}

#[test]
fn group_edges() {
    assert_eq!(parse("<'a'>"), text("a"));
    assert_eq!(parse("<a>"), lean_text("a"));
    assert_eq!(parse("<<a>>"), lean_text("a"));
    assert_eq!(parse("<<a b c>>"), tree3(lean_text("a"), lean_text("b"), lean_text("c")));
    roundtrip(&parse("<[a][b]>"));
    parse_err("<a b>");
    parse_err("<>");
}

#[test]
fn no_comma_edges() {
    assert_eq!(parse("(, 1 2)"), tuple(vec![int(1), int(2)]));
    assert_eq!(parse("[, a b]"), list(vec![lean_text("a"), lean_text("b")]));
    assert_eq!(parse("{, a .}"), map(vec![("a", Repr::Bit(Bit::new()))]));
    assert_eq!(parse("{, a [1, 2] b 3}"), {
        let mut map_value = Map::new();
        map_value.insert("a", list(vec![int(1), int(2)]));
        map_value.insert("b", int(3));
        Repr::Map(map_value)
    });
    assert_eq!(parse("{, a ![] 1}"), map(vec![("a", int(1))]));
    roundtrip(&parse("(, <a b c> d)"));
    roundtrip(&parse("{, a <b c d> b 2}"));
    parse_err("(,1 2)");
    parse_err("(, ![]1 2)");
    parse_err("(, 1, 2)");
    parse_err("[, a, b]");
    parse_err("{, a b c}");
    parse_err("{, a, 1}");
    parse_err("{, a}");
    parse_err("_(1 2)");
}

#[test]
fn schema_edges() {
    let mut schemas = SchemaSet::<Repr>::default();
    schemas.schema("same", |value: Repr| Ok(value));
    schemas.schema("raw", |value: Repr| Ok(Repr::text(schema_text(value)?)));

    assert_eq!(airlang_syntax::parse_with::<Repr, _>("same'(a)'", &schemas).unwrap(), text("(a)"));
    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("same([a][b])", &schemas).unwrap(),
        tuple(vec![list(vec![lean_text("a"), list(vec![lean_text("b")])])])
    );
    assert_eq!(
        airlang_syntax::parse_with::<Repr, _>("same<(, 1 2)>", &schemas).unwrap(),
        tuple(vec![int(1), int(2)])
    );
    assert_eq!(airlang_syntax::parse_with::<Repr, _>("raw'x'", &schemas).unwrap(), text("x"));
    assert_eq!(airlang_syntax::parse_with::<Repr, _>("raw<'x'>", &schemas).unwrap(), text("x"));
    airlang_syntax::parse_with::<Repr, _>("raw(a)", &schemas).unwrap_err();
    airlang_syntax::parse_with::<Repr, _>("_<>", &schemas).unwrap_err();
}

#[test]
fn display_and_types() {
    let value = parse("a b c");
    assert_eq!(format!("{value}"), "a b c");
    assert_eq!(format!("{value:#}"), "a b c");
    assert_eq!(format!("{value:?}"), "a b c");
    assert_eq!(format!("{value:#?}"), "a b c");
    assert_eq!(value.get_type(), ReprType::Tree);
    assert!(!value.is_unit());

    let value = parse("{a : .}");
    assert_eq!(format!("{value}"), "{a}");
    assert!(
        fmt(&value, FmtOptions { normalized: true, ..Default::default() }).contains("bit<'B'>")
    );

    let pretty_map = parse("{a : 1, b : 2}");
    assert_eq!(format!("{pretty_map:#}"), "{\n    a : 1,\n    b : 2,\n}");

    assert_eq!(parse("[]").get_type(), ReprType::List);
    assert_eq!(parse("()").get_type(), ReprType::Tuple);
    assert_eq!(parse("'a'").get_type(), ReprType::Text);
    assert_eq!(parse("a").get_type(), ReprType::LeanText);
    assert!(parse(".").is_unit());
}

#[test]
fn equality_and_order() {
    assert_ne!(parse("[a]"), parse("(a)"));
    assert_ne!(parse("'a'"), parse("a"));
    assert_ne!(parse("bit'0'"), parse("bit'00'"));
    assert_ne!(parse("{a : 1, b : 2}"), parse("{b : 2, a : 1}"));
    assert_eq!(parse("{a : 1, b : 2}"), parse("{a : 1, b : 2}"));
    assert_eq!(parse("12.30"), parse("12.3"));
    assert_ne!(parse("123"), parse("12.3"));
}

#[test]
fn pretty_nested() {
    let cases = [
        "[{a : [1, 2], b : 'x'}, ['y', (z)]]",
        "['a'|\n'b', 'c']",
        "{a : 'x'|\n'y', b : [1, 2]}",
        "[{a : {b : [1, 2]}}, {c : (d, e)}]",
        "{a : <b c d>, b : {c : [1, 2]}}",
    ];
    for source in cases {
        let value = parse(source);
        roundtrip(&value);
        let pretty = fmt(&value, FmtOptions { pretty: true, ..Default::default() });
        assert!(pretty.contains('\n'), "expected pretty output for `{source}`: {pretty}");
    }
}

struct CustomError;

impl std::fmt::Display for CustomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("custom error")
    }
}

#[test]
fn schema_errors() {
    let mut schemas = SchemaSet::<Repr>::default();
    schemas.schema("bad", |_value: Repr| Err(SchemaError::new("default error")));
    let error = airlang_syntax::parse_with::<Repr, _>("bad'x'", &schemas).unwrap_err();
    assert!(error.message().contains("default error"), "{}", error.message());
    assert_eq!(error.offset(), 0);

    let mut schemas: SchemaSet<Repr, CustomError> = SchemaSet::new();
    schemas.schema("bad", |_value: Repr| Err(CustomError));
    let error = airlang_syntax::parse_with::<Repr, _>("bad<a>", &schemas).unwrap_err();
    assert!(error.message().contains("custom error"), "{}", error.message());
}
