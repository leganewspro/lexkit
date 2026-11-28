//! The identity key of section 2 and the Identified Work fingerprint.

use crate::lexicon::{identity_family_of_work_type, related_work_types, IdentityFamily};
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

/// The numbers of a text in the form an identity key writes them: each in the form of
/// `fingerprint_number`, empty ones dropped, repeated ones kept once, in the order they came.
pub fn key_numbers<S: AsRef<str>>(numbers: &[S]) -> Vec<String> {
    let mut seen = Vec::new();
    for number in numbers {
        let number = fingerprint_number(number.as_ref());
        if !number.is_empty() && !seen.contains(&number) {
            seen.push(number);
        }
    }
    seen
}

/// The numbers of a key: in the form of `key_numbers`, sorted as text, so the order a title lists
/// them in does not change the key.
fn sorted_key_numbers<S: AsRef<str>>(numbers: &[S]) -> Vec<String> {
    let mut ns = key_numbers(numbers);
    ns.sort();
    ns
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn identity_key(
    family: IdentityFamily,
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
        IdentityFamily::Administrative => {
            let ns = sorted_key_numbers(numbers);
            format!("administrative|{ty}|{}|{date}|{order}", ns.join("+"))
        }
        IdentityFamily::Judicial => {
            let number = if numbers.is_empty() {
                sorted_key_numbers(case_numbers).join("+")
            } else {
                sorted_key_numbers(numbers).join("+")
            };
            // The catalogued Jurisdiction's key when it has one, else its folded name.
            format!("judicial|{}|{number}|{date}", jurisdiction.unwrap_or("-"))
        }
        IdentityFamily::Agreement if numbers.is_empty() => {
            let mut ps = parties.to_vec();
            ps.sort();
            format!("agreement|{ty}|{}|{date}", ps.join("+"))
        }
        f => {
            let family = serde_json::to_value(f)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            format!(
                "{family}|{ty}|{}|{date}|{order}",
                sorted_key_numbers(numbers).join("+")
            )
        }
    }
}

/// The legal orders an act can be filed under when its title does not say.
const LEGAL_ORDERS: [&str; 2] = ["CD", "OHADA"];

/// Every identity key that designates a text of these numbers: the key of the whole text and, for
/// a joint act, the key of each of its numbers, so a text cited by one of its numbers is found.
#[allow(clippy::too_many_arguments)]
pub(crate) fn identity_keys(
    family: IdentityFamily,
    work_type: Option<&str>,
    numbers: &[String],
    case_numbers: &[String],
    date: Option<&str>,
    jurisdiction: Option<&str>,
    parties: &[String],
    legal_order: Option<&str>,
) -> Vec<String> {
    let mut keys = vec![identity_key(
        family,
        work_type,
        numbers,
        case_numbers,
        date,
        jurisdiction,
        parties,
        legal_order,
    )];
    let single = !matches!(family, IdentityFamily::Judicial) && !numbers.is_empty();
    if single && key_numbers(numbers).len() > 1 {
        for number in key_numbers(numbers) {
            keys.push(identity_key(
                family,
                work_type,
                &[number],
                &[],
                date,
                jurisdiction,
                &[],
                legal_order,
            ));
        }
    }
    keys
}

/// The type a loose key writes where a key writes the Work Type: a loose key says « this family of
/// acts, these numbers, this day » and not which type, for a citation whose type is wrong or too
/// coarse (a « loi » that is an ordonnance-loi). A match on a loose key is accepted only when one
/// text has it.
const ANY_TYPE: &str = "*";

/// The keys a citation of an act can have in the corpus: its numbers and day with every Work Type
/// the cited type can designate (see `related_work_types`) and every legal order. Empty when the
/// citation names no type, no number or no whole day.
pub fn citation_keys(
    work_type: Option<&str>,
    numbers: &[String],
    date: Option<&str>,
) -> Vec<String> {
    let (Some(work_type), Some(date)) = (work_type, date.filter(|d| d.len() == 10)) else {
        return Vec::new();
    };
    if key_numbers(numbers).is_empty() {
        return Vec::new();
    }
    let mut keys = Vec::new();
    for ty in related_work_types(work_type) {
        let Some(family) =
            identity_family_of_work_type(ty).filter(|f| *f != IdentityFamily::Judicial)
        else {
            continue;
        };
        for order in LEGAL_ORDERS {
            keys.push(identity_key(
                family,
                Some(ty),
                numbers,
                &[],
                Some(date),
                None,
                &[],
                Some(order),
            ));
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

/// The loose keys of a citation: the family of the cited type, the numbers and the day, in each legal
/// order, whatever the type. See `ANY_TYPE`.
pub fn citation_loose_keys(
    work_type: Option<&str>,
    numbers: &[String],
    date: Option<&str>,
) -> Vec<String> {
    let (Some(work_type), Some(date)) = (work_type, date.filter(|d| d.len() == 10)) else {
        return Vec::new();
    };
    let Some(family) = identity_family_of_work_type(work_type) else {
        return Vec::new();
    };
    if key_numbers(numbers).is_empty() {
        return Vec::new();
    }
    if family == IdentityFamily::Judicial {
        return vec![judicial_loose_key(numbers, date)];
    }
    loose_keys(&[family], numbers, date)
}

/// The loose key of a decision: its number and day, whatever the Jurisdiction. A citation of a decision
/// rarely names the court, so this is the only key it can have; a match is accepted only when one
/// decision has it.
fn judicial_loose_key(numbers: &[String], date: &str) -> String {
    identity_key(
        IdentityFamily::Judicial,
        None,
        numbers,
        &[],
        Some(date),
        Some(ANY_TYPE),
        &[],
        None,
    )
}

/// The loose keys of a text: a key per family, number list and legal order with `ANY_TYPE` for the type.
fn loose_keys(families: &[IdentityFamily], numbers: &[String], date: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for family in families {
        for order in LEGAL_ORDERS {
            keys.extend(identity_keys(
                *family,
                Some(ANY_TYPE),
                numbers,
                &[],
                Some(date),
                None,
                &[],
                Some(order),
            ));
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

/// The loose keys of a title: its family, numbers and day, with `ANY_TYPE` for the type. A decision's
/// loose key has `ANY_TYPE` for the Jurisdiction, and its case number when it has no number.
pub(crate) fn title_loose_keys(
    family: IdentityFamily,
    numbers: &[String],
    case_numbers: &[String],
    date: Option<&str>,
    legal_order: Option<&str>,
) -> Vec<String> {
    let Some(date) = date.filter(|d| d.len() == 10) else {
        return Vec::new();
    };
    if matches!(family, IdentityFamily::Judicial) {
        let number = if numbers.is_empty() {
            case_numbers
        } else {
            numbers
        };
        return if key_numbers(number).is_empty() {
            Vec::new()
        } else {
            vec![judicial_loose_key(number, date)]
        };
    }
    if key_numbers(numbers).is_empty() {
        return Vec::new();
    }
    identity_keys(
        family,
        Some(ANY_TYPE),
        numbers,
        &[],
        Some(date),
        None,
        &[],
        legal_order,
    )
}

/// The keys of numbers typed by hand, such as an Identified Work: with a Work Type, the keys of that
/// type in each legal order. Without one there is no strict key. Empty without a number or a whole day.
pub fn typed_keys(work_type: Option<&str>, numbers: &[String], date: Option<&str>) -> Vec<String> {
    let (Some(work_type), Some(date)) = (work_type, date.filter(|d| d.len() == 10)) else {
        return Vec::new();
    };
    let numbers = key_numbers(numbers);
    if numbers.is_empty() {
        return Vec::new();
    }
    let family = identity_family_of_work_type(work_type).unwrap_or(IdentityFamily::Other);
    let mut keys = Vec::new();
    for order in LEGAL_ORDERS {
        keys.extend(identity_keys(
            family,
            Some(work_type),
            &numbers,
            &[],
            Some(date),
            None,
            &[],
            Some(order),
        ));
    }
    keys.sort();
    keys.dedup();
    keys
}

/// The loose keys of numbers typed by hand: those of the family of the Work Type, or, without a
/// Work Type, those of every family a normative act can have.
pub fn typed_loose_keys(
    work_type: Option<&str>,
    numbers: &[String],
    date: Option<&str>,
) -> Vec<String> {
    let Some(date) = date.filter(|d| d.len() == 10) else {
        return Vec::new();
    };
    let numbers = key_numbers(numbers);
    if numbers.is_empty() {
        return Vec::new();
    }
    let families: Vec<IdentityFamily> = match work_type {
        Some(t) => vec![identity_family_of_work_type(t).unwrap_or(IdentityFamily::Other)],
        None => vec![
            IdentityFamily::Legislation,
            IdentityFamily::Administrative,
            IdentityFamily::Agreement,
            IdentityFamily::Other,
        ],
    };
    loose_keys(&families, &numbers, date)
}
