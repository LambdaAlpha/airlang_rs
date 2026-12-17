pub(crate) fn is_graphic(c: char) -> bool {
    matches!(c, '\u{20}' ..= '\u{7e}')
}

pub(crate) fn is_delimiter(c: char) -> bool {
    matches!(c, ' ' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '\'')
}

pub(crate) fn is_plain(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| is_graphic(c) && !is_delimiter(c))
}
