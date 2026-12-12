use airlang_syntax::Repr;
use airlang_syntax::SchemaSet;

fn parse(src: &str) -> Repr {
    src.parse().unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
}

fn parse_with_ext(src: &str, schemas: &SchemaSet<Repr>) -> Repr {
    airlang_syntax::parse_with::<Repr, _>(src, schemas)
        .unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
}

fn parse_err(src: &str) {
    if let Ok(value) = src.parse::<Repr>() {
        panic!("`{src}` should not parse, got {value}");
    }
}

fn lean_text(value: &str) -> Repr {
    Repr::lean_text(value)
}

fn text(value: &str) -> Repr {
    Repr::text(value)
}

fn schemas() -> SchemaSet<Repr> {
    let mut schemas = SchemaSet::<Repr>::default();
    for name in ["schema", "f", "g", "h"] {
        schemas.schema(name, |value: Repr| Ok(value));
    }
    schemas
}

#[test]
fn prefix_sugar_examples() {
    let schemas = schemas();
    assert_eq!(parse_with_ext("schema'abc'", &schemas), parse_with_ext("schema<'abc'>", &schemas));
    assert_eq!(parse_with_ext("schema(a)", &schemas), parse_with_ext("schema<(a)>", &schemas));
    assert_eq!(parse_with_ext("schema[a]", &schemas), parse_with_ext("schema<[a]>", &schemas));
    assert_eq!(
        parse_with_ext("schema{a : 1}", &schemas),
        parse_with_ext("schema<{a : 1}>", &schemas)
    );
}

#[test]
fn text_examples() {
    assert_eq!(parse("'🜁: Alchemical Symbol For Air'"), text("🜁: Alchemical Symbol For Air"));
    assert_eq!(parse(r#"'"a"'^'a'^#1f701#27#22#20#9#d#a''"#), text("\"a\"'a'🜁'\" \t\r\n"));
    assert_eq!(
        parse(
            r#"    '()[]{}<>\|/'^_
    '"`^*+=-~_.,:;!?@#$%&'_!this is a comment
    ''#1f701#27#22#20#9#d#a''"#
        ),
        text("()[]{}<>\\|/'\"`^*+=-~_.,:;!?@#$%&🜁'\" \t\r\n")
    );
}

#[test]
fn lean_text_examples() {
    for src in ["a", "a_string", "str2", "%", "+", "+=", "+u", "?a", "a?", "!", "?"] {
        assert_eq!(parse(src), lean_text(src), "lean text literal `{src}`");
    }

    assert_eq!(parse("a-b"), lean_text("a-b"));
    assert_eq!(parse("a.b.c"), lean_text("a.b.c"));
    assert_eq!(parse("_'[0, 1, 2]'"), lean_text("[0, 1, 2]"));
    assert_eq!(parse(r#"_'"a"'^'a'^#3f#27#22#29#20#28''"#), lean_text(r#""a"'a'?'") ("#));
    assert_eq!(
        parse(
            r#"_'abcdefghijklmnopqrstuvwxyz'_
'()[]{}<>\|/'^_
'"`^*+=-~_.,:;!?@#$%&'_!this is a comment
' 0123456789'_
'ABCDEFGHIJKLMNOPQRSTUVWXYZ'"#
        ),
        lean_text(
            "abcdefghijklmnopqrstuvwxyz()[]{}<>\\|/'\"`^*+=-~_.,:;!?@#$%& \
             0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
        )
    );
}

#[test]
fn scalar_examples() {
    for src in [
        ".",
        "true",
        "false",
        "bit'01'",
        "bit'B101'",
        "bit'X1'",
        "bit'X01'",
        "bit<'Xabcdef'>",
        "123",
        "0-123",
        "0X7f",
        "0-B1110",
        "0-D123",
        "integer'-123'",
        "12.3",
        "0-12.3",
        "0-E-12*3.456",
        "decimal'-12.3'",
    ] {
        let _ = parse(src);
    }
    assert_eq!(parse("bit<'Xabcdef'>"), parse("bit'Xabcdef'"));
}

#[test]
fn list_and_map_examples() {
    for src in [
        "[]",
        "()",
        "[a, b]",
        "(a, b)",
        "(a)",
        "(a,)",
        "[a b c]",
        "(a b c)",
        "{}",
        "{a: 1, b: 2}",
        "{a: 1, b: 2,}",
        "{a, b: c}",
        "{a: [b: c]}",
        "{'a': 1}",
        "a b c: d",
        "a: c d e",
        "a: b: c",
        "a b c; d e: f",
        "a: b; c d",
    ] {
        let _ = parse(src);
    }
}

#[test]
fn tree_examples() {
    for src in ["a b c", "_ a b", "a b _", "a b c d e", "<a> d e", "_ <a b c> d"] {
        let _ = parse(src);
    }
    for (left, right) in [
        ("a b c; d e", "<a b c> d e"),
        ("a; b c", "a b c"),
        ("a b c;", "a b c"),
        ("a b c; d e;", "a b c; d e"),
        ("a; b c; d e; f g", "<<a b c> d e> f g"),
        ("a b c; d e; f g", "<<a b c> d e> f g"),
    ] {
        assert_eq!(parse(left), parse(right), "`{left}` = `{right}`");
    }
    let _ = parse("[a, b c d; e f, g h i]");
    let _ = parse("[a, b c d, e f g]");
}

#[test]
fn comment_examples() {
    for src in ["!<a>", "!(a, b)", "![a, b]", "!{a}", "!'comment'"] {
        let value = parse(&format!("{src} a"));
        assert_eq!(value, lean_text("a"), "comment `{src}`");
        parse_err(src);
    }
}

#[test]
fn invalid_separation_examples() {
    for src in [
        "!'a'(1)",
        "[1]!'a'",
        "[a,b]",
        "[a,!'b']",
        "{a:b}",
        "a:b",
        "{a:!'b' c}",
        "a;b c",
        "a;!'b' c d",
        "<a>b c",
        "<a>!'b' c d",
    ] {
        parse_err(src);
    }
}

#[test]
fn compact_examples() {
    assert_eq!(parse("(, 1 2 3)"), parse("(1, 2, 3)"));
    assert_eq!(parse("[, a b c]"), parse("[a, b, c]"));
    assert_eq!(parse("{, a 1 b 2}"), parse("{a: 1, b: 2}"));
    let schemas = schemas();
    assert_eq!(
        parse_with_ext("schema(, a b c)", &schemas),
        parse_with_ext("schema(a, b, c)", &schemas)
    );
}

#[test]
fn tail_examples() {
    let schemas = schemas();
    for (left, right) in [
        ("[a][b]", "[a, [b]]"),
        ("(a)(b)", "(a, (b))"),
        ("{a}[b]", "{a, '': [b]}"),
        ("[a][b][c]", "[a, [b, [c]]]"),
        ("[a]'b'", "[a, 'b']"),
        ("[a]g(c)", "[a, g(c)]"),
        ("{a}g(c)", "{a, '': g(c)}"),
        ("[a]<b c d>", "[a, b c d]"),
        ("[a]g(c)[d]", "[a, g(c, [d])]"),
        ("f(a)[b]", "f(a, [b])"),
        ("f(a)[b][c]", "f(a, [b, [c]])"),
        ("f(a)<b c d>", "f(a, b c d)"),
        ("f(a)'b'", "f(a, 'b')"),
        ("f(a)g(c)", "f(a, g(c))"),
        ("f(a)g(c)[d]", "f(a, g(c, [d]))"),
        ("f(a)[b]g(c)", "f(a, [b, g(c)])"),
        ("f(a)[b]g(c)[d]", "f(a, [b, g(c, [d])])"),
        ("f(a)[b]'c'", "f(a, [b, 'c'])"),
        ("f(a)g(c)h(d)", "f(a, g(c, h(d)))"),
        ("f(a)bit'01'", "f(a, bit'01')"),
    ] {
        assert_eq!(
            parse_with_ext(left, &schemas),
            parse_with_ext(right, &schemas),
            "`{left}` = `{right}`"
        );
    }
}
