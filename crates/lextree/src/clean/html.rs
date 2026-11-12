//! Removes the HTML tags that converted sources leave in their Markdown: rule C8.
//!
//! Only a closed list of tags is read, so « a < b » and `<https://…>` are never taken for markup. A `<br>` and a block
//! tag (`p`, `div`, `li`, …) end the line, the other tags go and their text stays: `1<sup>er</sup>` reads `1er`. A table
//! row keeps its `<br>`, which is how a canonical table writes a line break inside a cell. The step runs before the
//! block step, so a `<br>- item` becomes a list line like any other.

use super::{group, pattern, php, replace, Recorder, Rule};

pattern!(
    BREAK,
    r"(?i)</?(?:br|hr|p|div|tr|ul|ol|li|h[1-6]|table|thead|tbody|center|blockquote)(?:\s[^<>]*)?/?>"
);
pattern!(
    BREAK_IN_TABLE,
    r"(?i)</?(?:p|div|tr|ul|ol|li|h[1-6]|table|thead|tbody|center|blockquote|hr)(?:\s[^<>]*)?/?>"
);
pattern!(
    INLINE,
    r"(?i)</?(?:b|i|u|em|strong|span|font|a|sup|sub|small|big|s|strike|del|ins|code|mark|abbr|cite|tt|th|td)(?:\s[^<>]*)?/?>"
);

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    if !text.contains('<') {
        return text.to_string();
    }
    text.split('\n')
        .map(|line| {
            if line.contains('<') {
                self::line(line, rec)
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn line(line: &str, rec: &mut Recorder) -> String {
    let breaks = if php::ltrim(line).starts_with('|') {
        &*BREAK_IN_TABLE
    } else {
        &*BREAK
    };
    let result = replace(breaks, line, |c| {
        rec.edit(Rule::Html, group(c, 0), "⏎");
        "\n".into()
    });
    replace(&INLINE, &result, |c| {
        rec.edit(Rule::Html, group(c, 0), "");
        String::new()
    })
    .into_owned()
}
