use std::sync::LazyLock;

use regex::Regex;

use crate::text::Text;

static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\p{L}\p{M}\p{N}]+|[\r\n\u{0085}\u{2028}\u{2029}]|[^\s]")
        .expect("the token pattern is valid")
});

pub(super) fn is_line_break(c: char) -> bool {
    matches!(c, '\r' | '\n' | '\u{0085}' | '\u{2028}' | '\u{2029}')
}

pub(super) struct Token {
    pub(super) value: String,
    pub(super) start: usize,
    pub(super) end: usize,
}

pub(super) struct Tokens<'a> {
    text: &'a Text,
    folded: String,
    offsets: Vec<usize>,
}

impl<'a> Tokens<'a> {
    pub(super) fn new(text: &'a Text) -> Self {
        let (folded, offsets) = text.folded_with_offsets();
        Self {
            text,
            folded,
            offsets,
        }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = Token> + '_ {
        TOKEN.find_iter(&self.folded).filter_map(|token| {
            let start = self.offsets[token.start()];
            let end = self.offsets[token.end()];
            let value = match token.as_str() {
                "‐" | "‑" | "–" => "-".into(),
                _ => self.text.folded(start, end),
            };
            (!value.is_empty()).then_some(Token { value, start, end })
        })
    }
}
