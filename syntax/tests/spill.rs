use airlang_syntax::Bit;
use airlang_syntax::Int;
use airlang_syntax::Map;
use airlang_syntax::ParseRepr;
use airlang_syntax::Repr;
use airlang_syntax::SchemaError;
use airlang_syntax::SchemaSet;
use airlang_syntax::Tree;

fn ext() -> SchemaSet<Repr> {
    let mut schemas = SchemaSet::<Repr>::default();
    schemas.schema("f", |value: Repr| Ok(value));
    schemas.schema("g", |value: Repr| Ok(value));
    schemas.schema("h", |value: Repr| Ok(value));
    schemas.schema("u", |value: Repr| Ok(Repr::lean_text(schema_text(value)?.to_uppercase())));
    schemas.schema("count", |payload: Repr| match payload {
        Repr::List(list) => Ok(Repr::Int(Int::from(list.len() as i64))),
        _ => Err(SchemaError::new("expected a list or tuple")),
    });
    schemas
}

fn parse(src: &str, schemas: &SchemaSet<Repr>) -> Repr {
    airlang_syntax::parse_with::<Repr, _>(src, schemas)
        .unwrap_or_else(|e| panic!("parse `{src}` failed: {e}"))
}

fn parse_err(src: &str, schemas: &SchemaSet<Repr>) {
    if let Ok(value) = airlang_syntax::parse_with::<Repr, _>(src, schemas) {
        panic!("`{src}` should not parse, got {value}");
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

fn bit(value: &str) -> Repr {
    Repr::Bit(Bit::from_binary(value).unwrap())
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

#[test]
fn examples() {
    let schemas = ext();
    assert_eq!(parse("f(a)<b c d>", &schemas), parse("f(a, b c d)", &schemas));
    assert_eq!(parse("f(a)'b'", &schemas), parse("f(a, 'b')", &schemas));
    assert_eq!(parse("f(a)<'b'>", &schemas), parse("f(a, 'b')", &schemas));
    assert_eq!(parse("f(a)[b]g(c)[d]", &schemas), parse("f(a, [b, g(c, [d])])", &schemas));
}

#[test]
fn concrete_shapes() {
    let schemas = ext();
    assert_eq!(parse("f(a)", &schemas), tuple(vec![lean_text("a")]));
    assert_eq!(parse("f(a)[b]", &schemas), tuple(vec![lean_text("a"), list(vec![lean_text("b")])]));
    assert_eq!(
        parse("f(a)<b c d>", &schemas),
        tuple(vec![lean_text("a"), tree3(lean_text("b"), lean_text("c"), lean_text("d"))])
    );
    assert_eq!(parse("f(a)'b'", &schemas), tuple(vec![lean_text("a"), text("b")]));
    assert_eq!(parse("f(a)<'b'>", &schemas), tuple(vec![lean_text("a"), text("b")]));
    assert_eq!(
        parse("f(a)[b][c]", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b"), list(vec![lean_text("c")])])])
    );
    assert_eq!(
        parse("f(a)[b]g(c)[d]", &schemas),
        tuple(vec![
            lean_text("a"),
            list(vec![lean_text("b"), tuple(vec![lean_text("c"), list(vec![lean_text("d")])])])
        ])
    );
    assert_eq!(
        parse("f(a)g(c)", &schemas),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("c")])])
    );
    assert_eq!(
        parse("f(a)g(c)h(d)", &schemas),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("c"), tuple(vec![lean_text("d")])])])
    );
    assert_eq!(
        parse("f(a)[b]'c'", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b"), text("c")])])
    );
    assert_eq!(
        parse("f(a)[b]<'c'>", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b"), text("c")])])
    );
    assert_eq!(
        parse("f(a)[b]<c d e>", &schemas),
        tuple(vec![
            lean_text("a"),
            list(vec![lean_text("b"), tree3(lean_text("c"), lean_text("d"), lean_text("e"))])
        ])
    );
}

#[test]
fn host_payload_kinds() {
    let schemas = ext();
    assert_eq!(
        parse("f[a]g(c)", &schemas),
        list(vec![lean_text("a"), tuple(vec![lean_text("c")])])
    );
    assert_eq!(
        parse("f{a}g(c)", &schemas),
        map(vec![("a", Repr::Bit(Bit::new())), ("", tuple(vec![lean_text("c")]))])
    );
    assert_eq!(
        parse("f(a)(b)g(c)", &schemas),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("b"), tuple(vec![lean_text("c")])])])
    );
    assert_eq!(parse("f()'b'", &schemas), tuple(vec![text("b")]));
    assert_eq!(parse("f[]'b'", &schemas), list(vec![text("b")]));
    assert_eq!(parse("f{}'b'", &schemas), map(vec![("", text("b"))]));
    assert_eq!(parse("f()<'b'>", &schemas), tuple(vec![text("b")]));
    assert_eq!(parse("f[]<'b'>", &schemas), list(vec![text("b")]));
    assert_eq!(parse("f{}<'b'>", &schemas), map(vec![("", text("b"))]));
    assert_eq!(
        parse("f(a)[, b]", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b")])])
    );
    assert_eq!(
        parse("f(a)(, b)", &schemas),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("b")])])
    );
    assert_eq!(
        parse("f(a){, a 1}", &schemas),
        tuple(vec![lean_text("a"), map(vec![("a", int(1))])])
    );
    assert_eq!(
        parse("(, a)[b]", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b")])])
    );
    assert_eq!(
        parse("f(a)g(, b)", &schemas),
        tuple(vec![lean_text("a"), tuple(vec![lean_text("b")])])
    );
}

#[test]
fn prefix_units() {
    let schemas = ext();
    assert_eq!(parse("f(a)_'x'", &schemas), tuple(vec![lean_text("a"), lean_text("x")]));
    assert_eq!(parse("f(a)_<'x'>", &schemas), tuple(vec![lean_text("a"), lean_text("x")]));
    assert_eq!(parse("f(a)bit'01'", &schemas), tuple(vec![lean_text("a"), bit("01")]));
    assert_eq!(parse("f(a)bit<'01'>", &schemas), tuple(vec![lean_text("a"), bit("01")]));
    assert_eq!(parse("f(a)integer'1'", &schemas), tuple(vec![lean_text("a"), int(1)]));
    assert_eq!(parse("f(a)integer<'1'>", &schemas), tuple(vec![lean_text("a"), int(1)]));
    assert_eq!(
        parse("f(a)decimal'1.0'", &schemas),
        tuple(vec![lean_text("a"), parse("1.0", &schemas)])
    );
    assert_eq!(parse("f(a)g'x'", &schemas), tuple(vec![lean_text("a"), text("x")]));
    assert_eq!(parse("f(a)g<'x'>", &schemas), tuple(vec![lean_text("a"), text("x")]));
    assert_eq!(parse("f(a)u'x'", &schemas), tuple(vec![lean_text("a"), lean_text("X")]));
    assert_eq!(parse("f(a)u<'x'>", &schemas), tuple(vec![lean_text("a"), lean_text("X")]));
    assert_eq!(parse("f(a)g('x')", &schemas), tuple(vec![lean_text("a"), tuple(vec![text("x")])]));
    assert_eq!(parse("f(a)['x']", &schemas), tuple(vec![lean_text("a"), list(vec![text("x")])]));
    assert_eq!(
        parse("f(a)g[b]'c'", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b"), text("c")])])
    );
    assert_eq!(
        parse("f(a)g[b]<'c'>", &schemas),
        tuple(vec![lean_text("a"), list(vec![lean_text("b"), text("c")])])
    );
}

#[test]
fn terminal_spills_must_be_last() {
    let schemas = ext();
    parse_err("f(a)<b c d>g(e)", &schemas);
    parse_err("f(a)'b'g(c)", &schemas);
    parse_err("f(a)[b]'c'g(d)", &schemas);
    parse_err("f(a)[b]<c d e>g(e)", &schemas);
    parse_err("f(a)bit'01'g(c)", &schemas);
    parse_err("f(a)g'x'h(c)", &schemas);
    parse_err("f(a)_'x'g(c)", &schemas);
    parse_err("f(a)_'x'{b}", &schemas);
    parse_err("f(a)'b'{c}", &schemas);
    parse_err("f(a)<b c d>[e]", &schemas);
    parse_err("f(a)<b c d>'e'", &schemas);
    parse_err("f(a)<'b'>g(c)", &schemas);
    parse_err("f(a)[b]<'c'>g(d)", &schemas);
    parse_err("f(a)bit<'01'>g(c)", &schemas);
    parse_err("f(a)_'x'g(c)", &schemas);
    parse_err("f(a)u<'x'>g(c)", &schemas);
    parse_err("f(a)g<'x'>h(c)", &schemas);
    parse_err("f(a)bit<''>[b]", &schemas);
    parse_err("f(a)u'x'{b}", &schemas);
    parse_err("f(a)g'x'{b}", &schemas);
}

#[test]
fn initial_non_container_payloads_cannot_host() {
    let schemas = ext();
    parse_err("f'x'g(c)", &schemas);
    parse_err("f'x'[b]", &schemas);
    parse_err("f<x>g(c)", &schemas);
    parse_err("f<x>[b]", &schemas);
    parse_err("f'a'{b}", &schemas);
    parse_err("f<a b c>[d]", &schemas);
}

#[test]
fn containers_are_spill_hosts() {
    let schemas = ext();
    assert_eq!(parse("[a][b]", &schemas), list(vec![lean_text("a"), list(vec![lean_text("b")])]));
    assert_eq!(parse("(a)(b)", &schemas), tuple(vec![lean_text("a"), tuple(vec![lean_text("b")])]));
    assert_eq!(
        parse("{a}[b]", &schemas),
        map(vec![("a", Repr::Bit(Bit::new())), ("", list(vec![lean_text("b")]))])
    );
    assert_eq!(parse("[a]'b'", &schemas), list(vec![lean_text("a"), text("b")]));
    assert_eq!(parse("[a]g(c)", &schemas), list(vec![lean_text("a"), tuple(vec![lean_text("c")])]));
    assert_eq!(
        parse("{a}g(c)", &schemas),
        map(vec![("a", Repr::Bit(Bit::new())), ("", tuple(vec![lean_text("c")]))])
    );
    assert_eq!(parse("(a)bit'01'", &schemas), tuple(vec![lean_text("a"), bit("01")]));
    assert_eq!(
        parse("[a]<b c d>", &schemas),
        list(vec![lean_text("a"), tree3(lean_text("b"), lean_text("c"), lean_text("d"))])
    );
    assert_eq!(
        parse("[a]g(c)[d]", &schemas),
        list(vec![lean_text("a"), tuple(vec![lean_text("c"), list(vec![lean_text("d")])])])
    );
    assert_eq!(parse("[a]'b'#63''", &schemas), list(vec![lean_text("a"), text("bc")]));
    parse_err("[a]b", &schemas);
    parse_err("[a]1", &schemas);
    parse_err("[a]'b'[c]", &schemas);
    parse_err("[a]'b'{c}", &schemas);
    parse_err("[a]'b'<c>", &schemas);
    parse_err("[a]bit'01'[b]", &schemas);
    parse_err("[a] [b]", &schemas);
    parse_err("[a]![] [b]", &schemas);
}

#[test]
fn comment_payload_can_spill() {
    let schemas = ext();
    assert_eq!(parse("[a] ![]", &schemas), list(vec![lean_text("a")]));
    assert_eq!(parse("{a ![]g[1]: b}", &schemas), map(vec![("a", lean_text("b"))]));
    assert_eq!(parse("[a] ![]g(b)", &schemas), list(vec![lean_text("a")]));
    assert_eq!(parse("[a] ![]'b'", &schemas), list(vec![lean_text("a")]));
    assert_eq!(parse("[ ![]g(b)]", &schemas), list(vec![]));
    assert_eq!(parse("[ ![b]]", &schemas), list(vec![]));
    parse_err("[a]![]g(b)", &schemas);
    parse_err("[a] ![]g(b)x", &schemas);
}

#[test]
fn bare_forms_are_not_spill_forms() {
    let schemas = ext();
    parse_err("f(a)b", &schemas);
    parse_err("f(a)1", &schemas);
    parse_err("f(a)[b]c", &schemas);
    parse_err("f(a) [b]", &schemas);
    parse_err("f(a)![] [b]", &schemas);
    parse_err("f(a)[b]![] g(c)", &schemas);
    parse_err("f(a)nope(c)", &schemas);
}

#[test]
fn schema_sees_spilled_payload() {
    let schemas = ext();
    assert_eq!(parse("count(a)", &schemas), int(1));
    assert_eq!(parse("count(a)[b]", &schemas), int(2));
    assert_eq!(parse("count(a)[b]g(c)[d]", &schemas), int(2));
    assert_eq!(parse("count([a])[b]", &schemas), int(2));
    assert_eq!(parse("count(a)[b][c]", &schemas), int(2));
}

#[test]
fn spill_values_round_trip() {
    let schemas = ext();
    for source in ["f(a)[b]g(c)[d]", "f(a)[b]<c d e>", "f(a)[b]'c'", "f(a)[b]<'c'>", "f(a)g(c)h(d)"]
    {
        let value = parse(source, &schemas);
        let formatted = format!("{value}");
        let reparsed = formatted
            .parse::<Repr>()
            .unwrap_or_else(|e| panic!("reparse of `{formatted}` failed: {e}"));
        assert_eq!(reparsed, value, "roundtrip of `{source}`");
    }
}

#[test]
fn text_payload_extends_with_indicators() {
    let schemas = ext();
    assert_eq!(parse("f'a'#62''", &schemas), text("ab"));
    assert_eq!(parse("f(a)'b'#63''", &schemas), parse("f(a, 'bc')", &schemas));
    assert_eq!(parse("f(a)<'b'#63''>", &schemas), parse("f(a, 'bc')", &schemas));
}

#[test]
fn ill_formed_spill_units() {
    let schemas = ext();
    parse_err("f(a)<b c>", &schemas);
    parse_err("f(a)<>", &schemas);
    parse_err("f(a)[b", &schemas);
    parse_err("f(a)'b", &schemas);
}

#[test]
fn comments_break_adjacency() {
    let schemas = ext();
    assert_eq!(parse("f(a) ![comment]", &schemas), tuple(vec![lean_text("a")]));
    parse_err("f(a)![comment]", &schemas);
    parse_err("f(a)![comment]'b'", &schemas);
    parse_err("f(a)![comment]'b'g(c)", &schemas);
}
