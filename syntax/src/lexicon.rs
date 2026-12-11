pub(crate) fn is_graphic(c: char) -> bool {
    matches!(c, '\u{20}' ..= '\u{7e}')
}

pub(crate) fn is_delimiter(c: char) -> bool {
    matches!(c, ' ' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '\'')
}
