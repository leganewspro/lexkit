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

/// The fingerprint `IdentifiedWork::fingerprintOf` computes: numbers without
/// spaces, lower-cased, deduplicated and sorted, joined by `+`, then `|` and the day.
pub fn platform_fingerprint<S: AsRef<str>>(numbers: &[S], day: Option<&str>) -> Option<String> {
    let day = day.filter(|d| d.len() == 10)?;
    let mut ns: Vec<String> = numbers
        .iter()
        .map(|n| {
            n.as_ref()
                .chars()
                .filter(|c| !c.is_whitespace())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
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
