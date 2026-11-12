//! The identity key of section 2 and the platform's Identified Work fingerprint.

use crate::lexicon::Family;
use crate::text::{fold_char, is_combining};
use unicode_normalization::UnicodeNormalization;

/// Fold a name for comparison: NFC, lower-case, no accents, single spaces.
pub fn fold_name(s: &str) -> String {
    let folded: String = s
        .nfd()
        .filter(|c| !is_combining(*c))
        .map(fold_char)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A number as a fingerprint writes it: no spaces, lower case, and `/` for a `-`
/// between two digits, since `11-002` and `11/002` are the same law.
fn fingerprint_number(number: &str) -> String {
    let chars: Vec<char> = number
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    chars
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let between_digits = c == '-'
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && chars.get(i + 1).is_some_and(char::is_ascii_digit);
            if between_digits {
                '/'
            } else {
                c
            }
        })
        .collect()
}

/// The numbers of a text in the form a fingerprint writes them: each in the form of
/// `fingerprint_number`, empty ones dropped, repeated ones kept once, in the order they came.
pub fn fingerprint_numbers<S: AsRef<str>>(numbers: &[S]) -> Vec<String> {
    let mut seen = Vec::new();
    for number in numbers {
        let number = fingerprint_number(number.as_ref());
        if !number.is_empty() && !seen.contains(&number) {
            seen.push(number);
        }
    }
    seen
}

/// The fingerprint `IdentifiedWork::fingerprintOf` computes: numbers in the form of
/// `fingerprint_number`, deduplicated and sorted as text, joined by `+`, then `|` and the day.
pub fn platform_fingerprint<S: AsRef<str>>(numbers: &[S], day: Option<&str>) -> Option<String> {
    let day = day.filter(|d| d.len() == 10)?;
    let mut ns: Vec<String> = numbers
        .iter()
        .map(|n| fingerprint_number(n.as_ref()))
        .filter(|n| !n.is_empty())
        .collect();
    ns.sort();
    ns.dedup();
    (!ns.is_empty()).then(|| format!("{}|{day}", ns.join("+")))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn identity_key(
    family: Family,
    work_type: Option<&str>,
    numbers: &[String],
    case_numbers: &[String],
    date: Option<&str>,
    jurisdiction: Option<&str>,
    parties: &[String],
    legal_order: Option<&str>,
) -> String {
    let date = date.unwrap_or("-");
    let ty = work_type.unwrap_or("-");
    let order = legal_order.unwrap_or("-");
    match family {
        // Administrative acts: the set of primary numbers, order ignored.
        Family::Administrative => {
            let mut ns = numbers.to_vec();
            ns.sort();
            format!("administrative|{ty}|{}|{date}|{order}", ns.join("+"))
        }
        Family::Judicial => {
            let number = if numbers.is_empty() {
                case_numbers.join("+")
            } else {
                numbers.join("+")
            };
            // The platform Jurisdiction's key when it has one, else its folded name.
            format!("judicial|{}|{number}|{date}", jurisdiction.unwrap_or("-"))
        }
        Family::Agreement if numbers.is_empty() => {
            let mut ps = parties.to_vec();
            ps.sort();
            format!("agreement|{ty}|{}|{date}", ps.join("+"))
        }
        f => {
            let family = serde_json::to_value(f)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            format!("{family}|{ty}|{}|{date}|{order}", numbers.join("+"))
        }
    }
}
