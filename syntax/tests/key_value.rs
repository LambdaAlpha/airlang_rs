use airlang_syntax::FmtOptions;
use airlang_syntax::FmtRepr;
use airlang_syntax::KeyValue;
use airlang_syntax::Map;
use airlang_syntax::Repr;
use airlang_syntax::ReprType;
use airlang_syntax::Tree;

fn parse(src: &str) -> Repr {
    src.parse().unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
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

fn kv(key: &str, value: Repr) -> Repr {
    Repr::key_value(key, value)
}

fn list(items: Vec<Repr>) -> Repr {
    Repr::list(items)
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

fn fmt(repr: &Repr, options: FmtOptions) -> String {
    let mut out = String::new();
    repr.fmt(options, &mut out).unwrap();
    out
}

fn roundtrip(repr: &Repr) {
    for options in [
        FmtOptions::default(),
        FmtOptions { normalized: true, ..Default::default() },
        FmtOptions { compact: true, ..Default::default() },
        FmtOptions { pretty: true, ..Default::default() },
        FmtOptions { normalized: true, pretty: true, ..Default::default() },
        FmtOptions { compact: true, pretty: true, ..Default::default() },
    ] {
        let formatted = fmt(repr, options);
        let reparsed = formatted.parse::<Repr>().unwrap_or_else(|e| {
            panic!("reparse of `{formatted}` failed: {e}; options={options:?}")
        });
        assert_eq!(&reparsed, repr, "roundtrip failed for `{formatted}`; options={options:?}");
    }
}

#[test]
fn examples() {
    assert_eq!(parse("a b c: d"), tree3(lean_text("a"), lean_text("b"), kv("c", lean_text("d"))));
    assert_eq!(parse("a: c d e"), kv("a", tree3(lean_text("c"), lean_text("d"), lean_text("e"))));
    assert_eq!(parse("a: b: c"), kv("a", kv("b", lean_text("c"))));
    let left = leaf(tree3(lean_text("a"), lean_text("b"), lean_text("c")));
    let right = leaf(kv("e", lean_text("f")));
    assert_eq!(parse("a b c; d e: f"), tree(Some(left), lean_text("d"), Some(right)));
    assert_eq!(parse("a: b; c d"), kv("a", tree3(lean_text("b"), lean_text("c"), lean_text("d"))));
}

#[test]
fn invalid_examples() {
    for src in ["a b: c d", "a b c;: d", "a b c; d: e", "a:b", "a:", "'a':b", "a:![] b", "a: b c"] {
        parse_err(src);
    }
}

#[test]
fn key_forms() {
    assert_eq!(parse("a : b"), kv("a", lean_text("b")));
    assert_eq!(parse("'a': b"), kv("a", lean_text("b")));
    assert_eq!(parse("'a:b': c"), kv("a:b", lean_text("c")));
    assert_eq!(parse("a ![]: b"), kv("a", lean_text("b")));
    assert_eq!(parse("a: ![] b"), kv("a", lean_text("b")));
    assert_eq!(parse("_: b"), kv("_", lean_text("b")));
    assert_eq!(parse("true: b"), kv("true", lean_text("b")));
    parse_err("bit'01': b");
}

#[test]
fn odd_positions() {
    let right =
        Tree::new(Some(leaf(lean_text("c"))), lean_text("d"), Some(leaf(kv("e", lean_text("f")))));
    assert_eq!(
        parse("a b c d e: f"),
        tree(Some(leaf(lean_text("a"))), lean_text("b"), Some(Box::new(right)),)
    );
    parse_err("a b c d: e");
    parse_err("a: b c: d");
}

#[test]
fn tree_positions() {
    assert_eq!(
        parse("a <b: c> d"),
        tree(Some(leaf(lean_text("a"))), kv("b", lean_text("c")), Some(leaf(lean_text("d"))))
    );
    assert_eq!(
        parse("<a: b> c d"),
        tree(Some(leaf(kv("a", lean_text("b")))), lean_text("c"), Some(leaf(lean_text("d"))))
    );
    roundtrip(&parse("a <b: c> d"));
    roundtrip(&parse("<a: b> c d"));
}

#[test]
fn api() {
    let value = KeyValue::new("a", lean_text("b"));
    assert_eq!(value.key(), "a");
    assert_eq!(value.value(), &lean_text("b"));
    assert_eq!(value.clone().into_key(), "a");
    assert_eq!(value.clone().into_value(), lean_text("b"));
    assert_eq!(Repr::from(value), kv("a", lean_text("b")));
}

#[test]
fn colon_is_global_delimiter() {
    assert_eq!(parse("_'a:b'"), lean_text("a:b"));
    assert_eq!(parse("'a:b'"), text("a:b"));
    for src in ["a:b", ":", ":a", "a:", "{, a:b 1}", "{, : 1}", "(, :)"] {
        parse_err(src);
    }
}

#[test]
fn maps_contain_key_values() {
    assert_eq!(parse("{a: b: c}"), map(vec![("a", kv("b", lean_text("c")))]));
    assert_eq!(parse("{a: b : c}"), map(vec![("a", kv("b", lean_text("c")))]));
    assert_eq!(parse("{a: [b: c]}"), map(vec![("a", list(vec![kv("b", lean_text("c"))]))]));
    assert_eq!(parse("{a: <b: c>}"), map(vec![("a", kv("b", lean_text("c")))]));
    parse_err("{a: b c: d}");
    parse_err("{a: b c:(d) e}");
}

#[test]
fn type_and_roundtrip() {
    let value = parse("a b c: d");
    assert_eq!(value.get_type(), ReprType::Tree);
    let value = parse("a: b c d");
    assert_eq!(value.get_type(), ReprType::KeyValue);
    roundtrip(&value);
    roundtrip(&parse("a b c: d"));
    roundtrip(&parse("a: b: c"));
    roundtrip(&parse("a b c; d e: f"));
    roundtrip(&parse("{a: b: c}"));
    roundtrip(&parse("{'a:b': c: d}"));
}
