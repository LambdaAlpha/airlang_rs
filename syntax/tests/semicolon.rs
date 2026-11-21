use airlang_syntax::Bit;
use airlang_syntax::FmtOptions;
use airlang_syntax::FmtRepr;
use airlang_syntax::Map;
use airlang_syntax::Repr;
use airlang_syntax::Tree;

fn parse(src: &str) -> Repr {
    src.parse().unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
}

fn parse_err(src: &str) {
    if let Ok(value) = src.parse::<Repr>() {
        panic!("`{src}` should not parse, got {value}");
    }
}

fn id(value: &str) -> Repr {
    Repr::id(value)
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

fn tree3(left: Repr, root: Repr, right: Repr) -> Repr {
    Repr::tree(Some(leaf(left)), root, Some(leaf(right)))
}

fn tree_with_left(left: Repr, root: Repr, right: Repr) -> Repr {
    Repr::tree(Some(leaf(left)), root, Some(leaf(right)))
}

#[test]
fn examples() {
    assert_eq!(parse("a b c; d e"), parse("<a b c> d e"));
    assert_eq!(parse("a; b c; d e; f g"), parse("<<a b c> d e> f g"));
    assert_eq!(
        parse("[a, b c d, e f g]"),
        list(vec![id("a"), tree3(id("b"), id("c"), id("d")), tree3(id("e"), id("f"), id("g"))])
    );
    assert_eq!(
        parse("[a, b c d; e f, g h i]"),
        list(vec![
            id("a"),
            tree_with_left(tree3(id("b"), id("c"), id("d")), id("e"), id("f")),
            tree3(id("g"), id("h"), id("i"))
        ])
    );
}

#[test]
fn semicolon_left_groups_before_continuing() {
    assert_eq!(parse("a; b c"), parse("a b c"));
    assert_eq!(parse("a b c; d e"), parse("<a b c> d e"));
    assert_eq!(parse("a b c; d e f g"), parse("<a b c> d e f g"));
    assert_eq!(parse("a; b c d e"), parse("a b c d e"));
}

#[test]
fn left_nesting() {
    assert_eq!(parse("a b c; d e; f g"), parse("<<a b c> d e> f g"));
    assert_eq!(parse("a; b c; d e; f g"), parse("<<a b c> d e> f g"));
    assert_eq!(
        parse("a b c; d e; f g"),
        Repr::tree(
            Some(leaf(Repr::tree(
                Some(leaf(tree3(id("a"), id("b"), id("c")))),
                id("d"),
                Some(leaf(id("e")))
            ))),
            id("f"),
            Some(leaf(id("g")))
        )
    );
    assert_eq!(
        parse("a; b c; d e; f g"),
        Repr::tree(
            Some(leaf(Repr::tree(
                Some(leaf(tree3(id("a"), id("b"), id("c")))),
                id("d"),
                Some(leaf(id("e")))
            ))),
            id("f"),
            Some(leaf(id("g")))
        )
    );
}

#[test]
fn semicolon_positions_and_parity() {
    parse_err("a b; c d");
    parse_err("a; b c d");
    parse_err("a b c; d e f");
    parse_err("a; b");
    parse_err("; a");
    parse_err("a b c;; d e");
    parse_err("a b c; ; d e");
    parse_err("a b c; d e f; g h");
}

#[test]
fn trailing_semicolon() {
    assert_eq!(parse("a b c;"), parse("a b c"));
    assert_eq!(parse("a b c; d e;"), parse("a b c; d e"));
    assert_eq!(parse("<a b c;>"), parse("a b c"));
    parse_err("a b;");
    parse_err("a b c;;");
}

#[test]
fn containers_allow_semicolon() {
    let tree = tree_with_left(tree3(id("a"), id("b"), id("c")), id("d"), id("e"));
    assert_eq!(parse("[a b c; d e]"), list(vec![tree.clone()]));
    assert_eq!(parse("[a; b c]"), list(vec![parse("a b c")]));
    assert_eq!(parse("(a b c; d e)"), tuple(vec![tree]));
    assert_eq!(
        parse("{k : a b c; d e}"),
        map(vec![("k", tree_with_left(tree3(id("a"), id("b"), id("c")), id("d"), id("e")))])
    );
    assert_eq!(
        parse("{k : a b c; d e, j : f}"),
        map(vec![
            ("k", tree_with_left(tree3(id("a"), id("b"), id("c")), id("d"), id("e"))),
            ("j", id("f"))
        ])
    );
    assert_eq!(
        parse("[a, b c d; e f, g h i]"),
        list(vec![
            id("a"),
            tree_with_left(tree3(id("b"), id("c"), id("d")), id("e"), id("f")),
            tree3(id("g"), id("h"), id("i"))
        ])
    );
    assert_eq!(parse("[a b c;]"), list(vec![parse("a b c")]));
    parse_err("[a; b]");
    parse_err("[; a b c]");
    parse_err("(, a; b)");
}

#[test]
fn semicolon_inside_group() {
    assert_eq!(parse("<a b c; d e>"), parse("a b c; d e"));
    assert_eq!(parse("<a b c; d e>"), parse("<a b c> d e"));
    assert_eq!(parse("<<a b c; d e> f g>"), parse("<<a b c> d e> f g"));
    assert_eq!(parse("[a, b c d; e f, g h i]"), parse("[a, b c d; e f, g h i]"));
}

#[test]
fn semicolon_with_void_and_comments() {
    assert_eq!(parse("a b c ; d e"), parse("a b c; d e"));
    assert_eq!(parse("a b c ![] ; d e"), parse("a b c; d e"));
    assert_eq!(parse("a ![] b c; d e"), parse("a b c; d e"));
    parse_err("a b c; ![] d e f");
}

#[test]
fn semicolon_with_markers() {
    assert_eq!(
        parse("_ a b; c d"),
        Repr::tree(
            Some(leaf(Repr::tree(None, id("a"), Some(leaf(id("b")))))),
            id("c"),
            Some(leaf(id("d")))
        )
    );
    assert_eq!(
        parse("a b _; c d"),
        Repr::tree(
            Some(leaf(Repr::tree(Some(leaf(id("a"))), id("b"), None))),
            id("c"),
            Some(leaf(id("d")))
        )
    );
    parse_err("a _ b; c d");
}

#[test]
fn semicolon_is_a_delimiter() {
    assert_eq!(parse("id';'"), id(";"));
    assert_eq!(parse("';'"), Repr::text(";"));
    assert_eq!(parse("id'a;b'"), id("a;b"));
    assert_eq!(parse("{'a;b' : 1}"), map(vec![("a;b", parse("1"))]));
    parse_err(";");
    parse_err("a;b");
}

#[test]
fn semicolon_with_prefix_forms() {
    assert_eq!(
        parse("bit'01'; bit'10' bit'11'"),
        Repr::tree(
            Some(leaf(Repr::Bit(Bit::from_binary("01").unwrap()))),
            Repr::Bit(Bit::from_binary("10").unwrap()),
            Some(leaf(Repr::Bit(Bit::from_binary("11").unwrap())))
        )
    );
    assert_eq!(parse("1; 2 3"), parse("1 2 3"));
}

fn fmt(value: &Repr, options: FmtOptions) -> String {
    let mut out = String::new();
    value.fmt(options, &mut out).unwrap();
    out
}

#[test]
fn formatting_semicolons() {
    let value = parse("a b c; d e");
    assert_eq!(fmt(&value, FmtOptions::default()), "a b c; d e");
    assert_eq!(
        fmt(&value, FmtOptions { normalized: true, ..Default::default() }),
        "<id<'a'> id<'b'> id<'c'>> id<'d'> id<'e'>"
    );
    assert_eq!(
        fmt(&value, FmtOptions { id_mode: true, ..Default::default() }),
        "<id<'a'> id<'b'> id<'c'>> id<'d'> id<'e'>"
    );
    assert_eq!(fmt(&value, FmtOptions { pretty: true, ..Default::default() }), "a b c; d e");

    let nested = parse("a b c; d e; f g");
    assert_eq!(fmt(&nested, FmtOptions::default()), "a b c; d e; f g");
    assert_eq!(
        fmt(&nested, FmtOptions { normalized: true, ..Default::default() }),
        "<<id<'a'> id<'b'> id<'c'>> id<'d'> id<'e'>> id<'f'> id<'g'>"
    );
    assert_eq!(parse(&fmt(&nested, FmtOptions::default())), nested);
    assert_eq!(fmt(&parse("a; b c"), FmtOptions::default()), "a b c");
    assert_eq!(fmt(&parse("a b c; d e;"), FmtOptions::default()), "a b c; d e");

    let grouped = parse("<a b c> d e");
    assert_eq!(fmt(&grouped, FmtOptions::default()), "a b c; d e");
    assert_eq!(
        fmt(&grouped, FmtOptions { normalized: true, ..Default::default() }),
        "<id<'a'> id<'b'> id<'c'>> id<'d'> id<'e'>"
    );
    assert_eq!(parse(&fmt(&grouped, FmtOptions::default())), grouped);
    assert_eq!(parse(&fmt(&nested, FmtOptions { normalized: true, ..Default::default() })), nested);
}

#[test]
fn formatting_semicolons_in_containers() {
    let example = parse("[a, b c d; e f, g h i]");
    assert_eq!(fmt(&example, FmtOptions::default()), "[a, b c d; e f, g h i]");
    assert_eq!(
        fmt(&example, FmtOptions { normalized: true, ..Default::default() }),
        "[id<'a'>, <id<'b'> id<'c'> id<'d'>> id<'e'> id<'f'>, id<'g'> id<'h'> id<'i'>]"
    );

    let item = parse("[a b c; d e]");
    assert_eq!(fmt(&item, FmtOptions::default()), "[a b c; d e]");
    assert_eq!(parse(&fmt(&item, FmtOptions::default())), item);

    let deeper = parse("[a b c; d e; f g]");
    assert_eq!(fmt(&deeper, FmtOptions::default()), "[a b c; d e; f g]");
    assert_eq!(
        fmt(&deeper, FmtOptions { normalized: true, ..Default::default() }),
        "[<<id<'a'> id<'b'> id<'c'>> id<'d'> id<'e'>> id<'f'> id<'g'>]"
    );
    assert_eq!(parse(&fmt(&deeper, FmtOptions::default())), deeper);

    let map = parse("{k : a b c; d e}");
    assert_eq!(fmt(&map, FmtOptions::default()), "{k : a b c; d e}");
    assert_eq!(
        fmt(&map, FmtOptions { normalized: true, ..Default::default() }),
        "{'k' : <id<'a'> id<'b'> id<'c'>> id<'d'> id<'e'>}"
    );
    assert_eq!(parse(&fmt(&map, FmtOptions::default())), map);
}

#[test]
fn formatting_round_trip() {
    for source in [
        "a b c; d e",
        "a b c; d e; f g",
        "a; b c; d e; f g",
        "_ a b; c d",
        "a b _; c d",
        "a b c; d e f g; h i",
        "a b c; d <e f g; h i>",
        "a b c; d <e f g; h i> j k",
        "[a, b c d; e f, g h i]",
        "[a b c; d e]",
        "[a b c; d e; f g]",
        "{k : a b c; d e}",
        "[a, b c d, e f g]",
    ] {
        let value = parse(source);
        for options in [
            FmtOptions::default(),
            FmtOptions { normalized: true, ..Default::default() },
            FmtOptions { id_mode: true, ..Default::default() },
            FmtOptions { pretty: true, ..Default::default() },
        ] {
            let formatted = fmt(&value, options);
            let reparsed = formatted
                .parse::<Repr>()
                .unwrap_or_else(|e| panic!("reparse `{formatted}` failed: {e}"));
            assert_eq!(reparsed, value, "roundtrip `{source}` via `{formatted}`");
        }
    }
}
