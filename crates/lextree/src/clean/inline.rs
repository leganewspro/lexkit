//! Removes the inline Markdown of every line and keeps its text: rules C1, C7, C9 and C10.
//!
//! A Working Text has no bold, italic, underline, strikethrough or code: their markers go and the words stay. A link
//! keeps its label and loses its target, whatever the target is, `javascript:` included. An image goes. A bracket
//! followed by a parenthesis is a link only when the parenthesis holds something that looks like a target (a scheme, a
//! path, an anchor), so « [sic](voir article 5) » stays. A marker pairs with a partner on the same line, within 600
//! characters, and sits against text on the inside as Markdown flanks its delimiters; a lone `*` after a footnote
//! number or in `3 * 4` has no partner and stays, because removing it would change the wording. An escaped pipe stays
//! escaped, since it keeps a table cell together, and so does an escaped asterisk or plus at the start of a line
//! (`\* Modifié par la loi…`): it is a footnote mark the author typed, and unescaped it would read as a bullet.
//!
//! The step runs before the block step, so a bold-wrapped list item (`**1. ville de Kipushi:**`) and an escaped marker
//! (`\- item`, `1\. item`) reach it as the plain list line they are.

use super::{captures, group, is_match, pattern, php, replace, Recorder, Rule};

const MAX_ROUNDS: usize = 5;

pattern!(
    IMAGE,
    r"!(?<!\\!)\[[^\]\n]*\]\((?>(?:[^()\n]|\([^()\n]*\))*)\)"
);
pattern!(
    LINK,
    r"(?<!\\)\[([^\]\n]*)(?<!\\)\]\(((?>(?:[^()\n]|\([^()\n]*\))*))\)"
);
pattern!(
    TARGET,
    r"(?i)^\s*(?:[a-z][a-z0-9+.\-]*:|/|#|\.{1,2}/|www\.|(?:articles|works)/)"
);
pattern!(
    CUT_LINK,
    r"(?<!\\)\[([^\]\n]*)(?<!\\)\]\((?:https?://|www\.|/)[^\s()]*(?:\.{3}|…)?$"
);
pattern!(CODE, r"`([^`\n]{1,400})`|(?<!~)~~([^~\n]{1,600})~~(?!~)");
pattern!(EMPTY_EMPHASIS_BETWEEN_WORDS, r"(?<=[^\s*])\*{4,}(?=[^\s*])");
pattern!(EMPTY_EMPHASIS, r"\*{4,}");
pattern!(WHOLE_LINE, r"^([ \t]*)\*{1,3}([^*\n]+?)\*{1,3}[ \t]*$");
pattern!(PIPE_OPENER, r"^(\s*)\*{1,3}(?=\s*\|)");
pattern!(
    STRAY,
    r"(?<![*\\])\*{2,3}(?=[^\s*])|(?<=[^\s*])\*{2,3}(?![*])(?=\s|$)|(?<=\S)[ \t]+\*{2,3}[ \t]*$"
);
pattern!(
    BOLD_ITALIC,
    r"(?<![\\*])\*\*\*(?=[^\s*])(.{1,600}?)(?<=[^\s\\*])\*\*\*(?!\*)"
);
pattern!(
    BOLD,
    r"(?<![\\*])\*\*(?=[^\s*])(.{1,600}?)(?<=[^\s\\*])\*\*(?!\*)"
);
pattern!(
    ITALIC,
    r"(?<![\\*])\*(?=[^\s*])([^*\n]{1,600}?)(?<=[^\s\\*])\*(?!\*)"
);
pattern!(
    STRONG_UNDERSCORE,
    r"(?<![\p{L}\p{N}_])__(?=[^\s_])(.{1,600}?)(?<=[^\s_])__(?![\p{L}\p{N}_])"
);
pattern!(
    UNDERSCORE,
    r"(?<![\p{L}\p{N}_])_(?=[^\s_])([^_\n]{1,600}?)(?<=[^\s_])_(?![\p{L}\p{N}_])"
);
pattern!(
    ESCAPE,
    r#"^[ \t]*(?:\\[*+])+(?=\s)|\\([\\`*_{}\[\]()#+\-.!|~<>"'&$%,/:;=?@^])"#
);

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    let mut output = String::with_capacity(text.len());
    for (index, raw) in text.split('\n').enumerate() {
        if index > 0 {
            output.push('\n');
        }
        if raw.contains(['[', '`', '~', '\\', '*', '_']) {
            output.push_str(&line(raw, rec));
        } else {
            output.push_str(raw);
        }
    }
    output
}

fn line(line: &str, rec: &mut Recorder) -> String {
    let mut line = line.to_string();
    if line.contains('[') {
        line = images(&line, rec);
        line = links(&line, rec);
        line = cut_links(&line, rec);
    }
    if line.contains('`') || line.contains("~~") {
        line = code(&line, rec);
    }
    if line.contains('\\') {
        line = escapes(&line, rec);
    }
    if line.contains('*') || line.contains('_') {
        let l = empty_emphasis(&line, rec);
        let l = whole_line(&l, rec);
        let l = emphasis(&l, rec);
        return stray_markers(&l, rec);
    }
    line
}

fn images(line: &str, rec: &mut Recorder) -> String {
    replace(&IMAGE, line, |c| {
        rec.edit(Rule::Images, group(c, 0), "");
        String::new()
    })
    .into_owned()
}

fn links(line: &str, rec: &mut Recorder) -> String {
    replace(&LINK, line, |c| {
        if !is_match(&TARGET, group(c, 2)) {
            return group(c, 0).to_string();
        }
        rec.edit(Rule::Links, group(c, 0), group(c, 1));
        group(c, 1).to_string()
    })
    .into_owned()
}

/// A link cut off at the end of the line, as an excerpt truncated in the middle of its target leaves it, goes with
/// its target and keeps its label.
fn cut_links(line: &str, rec: &mut Recorder) -> String {
    replace(&CUT_LINK, line, |c| {
        rec.edit(Rule::Links, group(c, 0), group(c, 1));
        group(c, 1).to_string()
    })
    .into_owned()
}

fn code(line: &str, rec: &mut Recorder) -> String {
    replace(&CODE, line, |c| {
        let text = match c.get(2) {
            Some(m) => m.as_str(),
            None => group(c, 1),
        };
        rec.edit(Rule::Emphasis, group(c, 0), text);
        text.to_string()
    })
    .into_owned()
}

/// Removes a run of four or more asterisks, which is two emphases back to back or none at all. Between two words it
/// stands for the cell border a table lost (`**N°****Libellés**`), so it leaves a space.
fn empty_emphasis(line: &str, rec: &mut Recorder) -> String {
    if !line.contains("****") {
        return line.to_string();
    }
    let line = replace(&EMPTY_EMPHASIS_BETWEEN_WORDS, line, |c| {
        rec.edit(Rule::Emphasis, group(c, 0), " ");
        " ".into()
    });
    replace(&EMPTY_EMPHASIS, &line, |c| {
        rec.edit(Rule::Emphasis, group(c, 0), "");
        String::new()
    })
    .into_owned()
}

/// Removes the markers of a line wrapped in emphasis, even when a space sits inside a marker or the two runs differ
/// in length (`**TITRE V : Prevention **`, `**Article. 81.***`), which Markdown would not render but whose author
/// meant a heading.
fn whole_line(line: &str, rec: &mut Recorder) -> String {
    let Some(c) = captures(&WHOLE_LINE, line) else {
        return line.to_string();
    };
    let inner = php::trim(group(&c, 2));
    if inner.is_empty() {
        return line.to_string();
    }
    rec.edit(Rule::Emphasis, line, inner);
    format!("{}{}", group(&c, 1), inner)
}

/// Removes a run of two or three asterisks that found no partner but sits against a word (`: **Dispositions`,
/// `Prevention**`), a run at the end of a line after a space (`Source : Haute Cour **`), and the asterisks that open
/// a line of pipes (`*| Juridiction :**`). A run set apart by spaces (`** Modifié par la loi`) is a footnote mark and
/// stays.
fn stray_markers(line: &str, rec: &mut Recorder) -> String {
    if !line.contains('*') {
        return line.to_string();
    }
    let line = replace(&PIPE_OPENER, line, |c| group(c, 1).to_string());
    if !line.contains("**") {
        return line.into_owned();
    }
    replace(&STRAY, &line, |c| {
        rec.edit(Rule::Emphasis, group(c, 0), "");
        String::new()
    })
    .into_owned()
}

fn emphasis(line: &str, rec: &mut Recorder) -> String {
    let patterns = [
        &*BOLD_ITALIC,
        &*BOLD,
        &*ITALIC,
        &*STRONG_UNDERSCORE,
        &*UNDERSCORE,
    ];
    let mut line = line.to_string();
    for _ in 0..MAX_ROUNDS {
        let mut changed = false;
        for pattern in patterns {
            line = replace(pattern, &line, |c| {
                changed = true;
                rec.edit(Rule::Emphasis, group(c, 0), group(c, 1));
                group(c, 1).to_string()
            })
            .into_owned();
        }
        if !changed {
            break;
        }
    }
    line
}

fn escapes(line: &str, rec: &mut Recorder) -> String {
    replace(&ESCAPE, line, |c| match c.get(1) {
        Some(m) if m.as_str() != "|" => {
            rec.edit(Rule::Escapes, group(c, 0), m.as_str());
            m.as_str().to_string()
        }
        _ => group(c, 0).to_string(),
    })
    .into_owned()
}
