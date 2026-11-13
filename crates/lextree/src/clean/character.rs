//! Makes the characters of a text valid, visible and in one form: rules A1 to A6 and B1.
//!
//! It removes control characters, except STX and the Word non-breaking hyphen between two letters or digits, which
//! stand for a typed hyphen (`vice\x02président` in 293 CCJA decisions) and become one. It unifies line breaks,
//! decodes HTML entities, resolves soft hyphens and zero-width characters, normalizes to NFC and turns unusual space
//! separators into spaces. A soft hyphen between two lowercase letters is a hyphenation point and goes; anywhere else
//! between letters or digits (`MIN­ECO`, `n°6­009`) it stands for a typed hyphen and becomes one, since dropping it
//! would merge a reference. The no-break space and the narrow no-break space stay, as French typography needs them.
//! The replacement character is kept and counted, never guessed.

use unicode_normalization::{is_nfc, is_nfc_quick, IsNormalized, UnicodeNormalization};

use super::entities::NAMED;
use super::{code_point, group, pattern, replace, Recorder, Rule};

const MAX_ENTITY_ROUNDS: usize = 3;

pattern!(TYPED_HYPHEN, r"(?<=[\p{L}\p{N}])[\x02\x1E](?=[\p{L}\p{N}])");
pattern!(
    CONTROL,
    r"[\x00-\x08\x0E-\x1F\x7F\x{80}-\x{84}\x{86}-\x{9F}]"
);
pattern!(LINE_BREAK, r"\r\n|[\r\x0B\x0C\x{85}\x{2028}\x{2029}]");
pattern!(
    ENTITY,
    r"&(?:#[0-9]{1,7}|#[xX][0-9a-fA-F]{1,6}|[A-Za-z][A-Za-z0-9]{1,31});"
);
pattern!(SOFT_HYPHEN_IN_WORD, r"(?<=\p{Ll})\x{00AD}(?=\p{Ll})");
pattern!(
    SOFT_HYPHEN_IN_CODE,
    r"(?<=[\p{L}\p{N}])\x{00AD}(?=[\p{L}\p{N}])"
);
pattern!(SOFT_HYPHEN, r"\x{00AD}");
pattern!(ZERO_WIDTH, r"[\x{200B}-\x{200D}\x{2060}\x{FEFF}]");
pattern!(
    SPACE_SEPARATOR,
    r"[\x{1680}\x{2000}-\x{200A}\x{205F}\x{3000}]"
);
pattern!(UNREADABLE, r".{0,24}\x{FFFD}.{0,24}");

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    let text = control_characters(text, rec);
    let text = line_breaks(&text, rec);
    let text = entities(&text, rec);
    let text = invisible_characters(&text, rec);
    let text = normalize(text, rec);
    let text = space_separators(&text, rec);
    unreadable_characters(&text, rec);
    text
}

/// Whether the text holds a character of the class: one pass over the text, much cheaper than a pattern that finds
/// nothing, so each rule only runs its pattern on the texts it can change.
fn holds(text: &str, class: impl Fn(char) -> bool) -> bool {
    text.chars().any(class)
}

fn is_control(c: char) -> bool {
    matches!(c, '\x00'..='\x08' | '\x0E'..='\x1F' | '\x7F'..='\u{84}' | '\u{86}'..='\u{9F}')
}

fn control_characters(text: &str, rec: &mut Recorder) -> String {
    if !holds(text, |c| is_control(c) || c == '\x1E') {
        return text.to_string();
    }
    let text = replace(&TYPED_HYPHEN, text, |c| {
        rec.edit(
            Rule::ControlCharacters,
            &format!("{} between letters", code_point(group(c, 0))),
            "-",
        );
        "-".into()
    });
    replace(&CONTROL, &text, |c| {
        rec.edit(Rule::ControlCharacters, &code_point(group(c, 0)), "");
        String::new()
    })
    .into_owned()
}

fn line_breaks(text: &str, rec: &mut Recorder) -> String {
    if !holds(text, |c| {
        matches!(
            c,
            '\r' | '\x0B' | '\x0C' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    }) {
        return text.to_string();
    }
    replace(&LINE_BREAK, text, |_| {
        rec.count(Rule::LineBreaks, 1);
        "\n".into()
    })
    .into_owned()
}

fn entities(text: &str, rec: &mut Recorder) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut text = text.to_string();
    for _ in 0..MAX_ENTITY_ROUNDS {
        let mut decoded = 0;
        text = replace(&ENTITY, &text, |c| {
            let entity = group(c, 0);
            match decode(entity) {
                Some(character) if !character.is_empty() => {
                    decoded += 1;
                    rec.edit(Rule::Entities, entity, &character);
                    character
                }
                _ => entity.to_string(),
            }
        })
        .into_owned();
        if decoded == 0 {
            break;
        }
    }
    control_characters(&text, rec)
}

/// What `html_entity_decode($entity, ENT_QUOTES | ENT_HTML5, 'UTF-8')` gives for one entity, or `None` when PHP
/// leaves it as it is.
fn decode(entity: &str) -> Option<String> {
    let body = &entity[1..entity.len() - 1];
    if let Some(number) = body.strip_prefix('#') {
        let value = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse::<u32>().ok()?,
        };
        if !decodes(value) {
            return None;
        }
        return char::from_u32(value).map(String::from);
    }
    NAMED
        .binary_search_by(|(name, _)| name.as_bytes().cmp(body.as_bytes()))
        .ok()
        .map(|i| NAMED[i].1.to_string())
}

/// Whether PHP decodes a numeric entity of this code point. It keeps the C0 controls but tab, line feed and form
/// feed, DEL and the C1 controls, the surrogates, the noncharacters and anything past U+10FFFF.
fn decodes(cp: u32) -> bool {
    let kept = matches!(cp, 0x00..=0x08 | 0x0B | 0x0D..=0x1F | 0x7F..=0x9F | 0xD800..=0xDFFF | 0xFDD0..=0xFDEF)
        || cp & 0xFFFE == 0xFFFE
        || cp > 0x10FFFF;
    !kept
}

fn invisible_characters(text: &str, rec: &mut Recorder) -> String {
    let mut text = text.to_string();
    if text.contains('\u{00AD}') {
        text = replace(&SOFT_HYPHEN_IN_WORD, &text, |_| {
            rec.edit(
                Rule::InvisibleCharacters,
                "U+00AD between letters",
                "removed",
            );
            String::new()
        })
        .into_owned();
        text = replace(&SOFT_HYPHEN_IN_CODE, &text, |_| {
            rec.edit(Rule::InvisibleCharacters, "U+00AD in a code or number", "-");
            "-".into()
        })
        .into_owned();
        text = replace(&SOFT_HYPHEN, &text, |_| {
            rec.count(Rule::InvisibleCharacters, 1);
            String::new()
        })
        .into_owned();
    }
    if !holds(&text, |c| {
        matches!(c, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}')
    }) {
        return text;
    }
    replace(&ZERO_WIDTH, &text, |c| {
        rec.edit(Rule::InvisibleCharacters, &code_point(group(c, 0)), "");
        String::new()
    })
    .into_owned()
}

fn normalize(text: String, rec: &mut Recorder) -> String {
    if is_nfc_quick(text.chars()) == IsNormalized::Yes || is_nfc(&text) {
        return text;
    }
    let normalized: String = text.nfc().collect();
    let removed = text
        .chars()
        .count()
        .saturating_sub(normalized.chars().count());
    rec.count(Rule::Normalization, removed.max(1) as u64);
    normalized
}

fn space_separators(text: &str, rec: &mut Recorder) -> String {
    if !holds(text, |c| {
        matches!(
            c,
            '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{205F}' | '\u{3000}'
        )
    }) {
        return text.to_string();
    }
    replace(&SPACE_SEPARATOR, text, |c| {
        rec.edit(Rule::SpaceSeparators, &code_point(group(c, 0)), " ");
        " ".into()
    })
    .into_owned()
}

fn unreadable_characters(text: &str, rec: &mut Recorder) {
    if !text.contains('\u{FFFD}') {
        return;
    }
    for m in UNREADABLE.find_iter(text).flatten() {
        rec.edit(Rule::UnreadableCharacter, m.as_str(), m.as_str());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_entities_as_php_does() {
        assert_eq!(decode("&amp;").as_deref(), Some("&"));
        assert_eq!(decode("&AMP;").as_deref(), Some("&"));
        assert_eq!(decode("&Amp;"), None);
        assert_eq!(decode("&#x41;").as_deref(), Some("A"));
        assert_eq!(decode("&#0065;").as_deref(), Some("A"));
        assert_eq!(decode("&#12;").as_deref(), Some("\u{c}"));
        assert_eq!(decode("&#13;"), None);
        assert_eq!(decode("&#1114112;"), None);
        assert_eq!(decode("&#xFFFE;"), None);
        assert_eq!(decode("&#x1FFFF;"), None);
    }

    #[test]
    fn the_entity_table_is_sorted() {
        assert!(NAMED
            .windows(2)
            .all(|w| w[0].0.as_bytes() < w[1].0.as_bytes()));
    }
}
