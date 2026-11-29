//! Reading and classifying reference numbers.
//!
//! The reader never repairs a number. It decides where the number starts and
//! ends (rules G5, U5), computes the mechanical canonical form, and labels
//! suspect shapes `ocr_suspected` (rule G11).

use unicode_normalization::UnicodeNormalization;

use crate::lexicon::vocabulary::{active, Vocabulary};
use crate::lexicon::{canonical_case_number, is_known_roll, split_case_number};
use crate::record::{Mention, Reference, ReferenceKind, Scheme, Status};
use crate::text::Text;

/// `n°`, `N°`, `nº`, `n °`, `no` + digit, `no.`, `N.`. Returns the end of the prefix.
pub fn prefix_at(t: &Text, p: usize) -> Option<usize> {
    prefix_with_vocabulary(t, p, active())
}

pub(crate) fn prefix_with_vocabulary(t: &Text, p: usize, vocabulary: &Vocabulary) -> Option<usize> {
    t.at(p)?;
    if p > 0 && t.chars[p - 1].is_alphanumeric() {
        return None;
    }
    vocabulary
        .reference_prefixes
        .iter()
        .filter_map(|prefix| {
            let end = p + prefix.form.chars().count();
            let raw = t.chars.get(p..end)?;
            let matches = raw
                .iter()
                .zip(prefix.form.chars())
                .all(|(actual, expected)| actual.eq_ignore_ascii_case(&expected));
            (matches
                && (!prefix.followed_by_digit || t.at(end).is_some_and(|c| c.is_ascii_digit())))
            .then_some(end)
        })
        .max()
}

const TRAILING: &[char] = &[',', ';', ':', ')', '»', '"', '”'];

/// Read a reference starting at `p` (first char after the prefix and spaces).
/// Joins `001 /CAB`, `189 / CAB`, `23/14 B` and `083 bis/CAB` into one span.
pub fn read_reference(t: &Text, p: usize) -> Option<(usize, usize)> {
    let c = t.at(p)?;
    if !c.is_alphanumeric() {
        return None;
    }
    let mut e = t.run_end(p);
    // `200/CAB/2022,n°00058/CAB`: a comma glued to the next prefix ends the number.
    if let Some(c) = (p..e).find(|&i| t.chars[i] == ',' && prefix_at(t, t.skip_ws(i + 1)).is_some())
    {
        e = c;
    }
    loop {
        let q = t.skip_ws(e);
        if q >= t.len() || q == e {
            break;
        }
        // Spaced separator: `001 /CAB`, `189 / CAB`. A number that ends with a
        // slash before a French word (`005/CAB/MEL/ du`) ends there.
        // `0168/PMK/ DU 04 JUIN 2014`: `du` ends the number in any case.
        // `839 / Rôle Pénal 4719`: the next roll is another case number.
        let after_slash = if t.chars[q] == '/' {
            t.skip_ws(q + 1)
        } else {
            q
        };
        if t.word_is(after_slash, "role").is_some() {
            break;
        }
        let next_is_word = t.word_end(q).is_some_and(|we| {
            t.chars[q..we].iter().all(|c| c.is_lowercase()) || t.folded(q, we) == "du"
        });
        if (t.chars[e - 1] == '/' && !next_is_word) || t.chars[q] == '/' {
            e = t.run_end(q);
            continue;
        }
        // Detached suffix after a digit: `23/14 B`, `083 bis`.
        if t.chars[e - 1].is_ascii_digit() {
            if let Some(we) = t.word_end(q) {
                let w = t.folded(q, we);
                let single = we - q == 1 && t.chars[q].is_ascii_alphabetic();
                let follows_ok = t
                    .at(we)
                    .is_none_or(|c| c.is_whitespace() || matches!(c, '/' | ',' | ';'));
                // A lone `a` or `y` is a French word, not a suffix.
                let word_like = matches!(w.as_str(), "a" | "y" | "e" | "o");
                if ((single && !word_like) || w == "bis" || w == "ter") && follows_ok {
                    e = if t.at(we) == Some('/') {
                        t.run_end(we)
                    } else {
                        we
                    };
                    continue;
                }
            }
        }
        // Spaced continuation of an administrative number: `034 CAB/MIN.FIN/2022`,
        // `MININTER SEDECAC/SLBJ/050/2024`, `MIN. COMEXT/2022`. The next run
        // continues the number when it starts with a capital letter, carries a
        // slash and does not open a new reference. A run starting with a digit
        // never continues it, so a date such as `06/12/2024` is not absorbed.
        // A comma or semicolon before the space separates the numbers of a joint
        // act, and a `du` glued to the last digit (`MIN/2017du`) is left to the
        // date reader.
        let mut next_end = t.run_end(q);
        if next_end - q > 3
            && t.folded(next_end - 2, next_end) == "du"
            && t.chars[next_end - 3].is_ascii_digit()
        {
            next_end -= 2;
        }
        if t.chars[q].is_uppercase()
            && !matches!(t.chars[e - 1], ',' | ';')
            && prefix_at(t, q).is_none()
            && t.chars[q..next_end].contains(&'/')
            && t.chars[p..e]
                .iter()
                .any(|c| c.is_ascii_digit() || *c == '/')
        {
            e = next_end;
            continue;
        }
        break;
    }
    // A closing dot after a digit ends the sentence; after a letter it ends an abbreviation (`T.P.`).
    while e > p
        && (TRAILING.contains(&t.chars[e - 1])
            || (t.chars[e - 1] == '.' && e - 1 > p && t.chars[e - 2].is_ascii_digit()))
    {
        e -= 1;
    }
    (e > p).then_some((p, e))
}

/// Mechanical canonical form: NFC, drop whitespace, upper-case. Never repairs.
pub fn canonical(raw: &str) -> String {
    raw.nfc()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_uppercase())
        .collect()
}

pub fn scheme_of(raw: &str) -> Scheme {
    let segs: Vec<&str> = raw.split('/').map(str::trim).collect();
    let starts_digit = |s: &str| s.chars().next().is_some_and(|c| c.is_ascii_digit());
    let has_alpha_seg = segs
        .iter()
        .any(|s| s.chars().filter(|c| c.is_alphabetic()).count() >= 2);
    let folded = raw.to_lowercase();
    if folded.contains("bis/") || folded.ends_with("bis/t.p.") {
        return Scheme::Historical;
    }
    if segs.len() == 2 && segs.iter().all(|s| starts_digit(s)) && !has_alpha_seg {
        Scheme::Legislative
    } else if segs.len() >= 3 && has_alpha_seg {
        Scheme::Administrative
    } else if segs.len() == 1 && raw.contains('-') && starts_digit(raw) {
        Scheme::Historical
    } else if segs.len() == 2 && segs.iter().all(|s| starts_digit(s)) {
        // `23/14bis` lands here.
        Scheme::Legislative
    } else if segs.len() == 2 && has_alpha_seg {
        Scheme::Administrative
    } else {
        Scheme::Other
    }
}

/// A date-like `dd/mm/yyyy` run inside a number (rule U5).
pub fn has_embedded_date(raw: &str) -> bool {
    let segs: Vec<&str> = raw.split('/').collect();
    segs.windows(3).any(|w| {
        let num = |s: &str, lo: usize, hi: usize| {
            (lo..=hi).contains(&s.len()) && s.chars().all(|c| c.is_ascii_digit())
        };
        if !(num(w[0], 1, 2) && num(w[1], 1, 2) && num(w[2], 4, 4)) {
            return false;
        }
        let d: u32 = w[0].parse().unwrap_or(0);
        let m: u32 = w[1].parse().unwrap_or(0);
        (1..=31).contains(&d) && (1..=12).contains(&m)
    })
}

/// Why a number looks corrupted, if it does.
pub fn suspicion(raw: &str) -> Option<&'static str> {
    if raw
        .chars()
        .any(|c| !(c.is_alphanumeric() || matches!(c, '/' | '.' | '-' | '&' | ' ' | '_')))
    {
        return Some("Unexpected character inside the number.");
    }
    if raw.contains("//") || raw.contains("/.") || raw.contains("./") {
        return Some("Empty segment between separators; possibly a recognition error.");
    }
    for seg in raw.split('/') {
        let s: Vec<char> = seg.chars().collect();
        // `0.13`: digit, dot, digit at the start of a segment.
        if s.len() >= 3 && s[0].is_ascii_digit() && s[1] == '.' && s[2].is_ascii_digit() {
            return Some("Dot between digits; possibly a recognition error.");
        }
        // `251CAB`: digits glued to an office code (3+ capitals).
        let nd = s.iter().take_while(|c| c.is_ascii_digit()).count();
        if nd > 0 && s.len() - nd >= 3 && s[nd..].iter().all(|c| c.is_ascii_uppercase()) {
            return Some("Digits glued to letters; a separator may be missing.");
        }
    }
    None
}

/// Build a reference record from a span.
pub fn build(
    t: &Text,
    (s, e): (usize, usize),
    kind: ReferenceKind,
    scheme: Option<Scheme>,
) -> Reference {
    let raw = t.slice(s, e);
    let mut m = Mention::clear(t, s, e);
    if let Some(why) = suspicion(&raw) {
        m.status = Status::OcrSuspected;
        m.note = Some(why.to_string());
    }
    // A roll is written in its short form, tied to the case number (`RC1606`).
    // A judicial number that opens with a known roll (`N° R.P 1083`) is one too.
    let roll_number = scheme == Some(Scheme::Judicial)
        && split_case_number(&raw).is_some_and(|(roll, _)| is_known_roll(roll));
    let canonical = match kind {
        ReferenceKind::CaseNumber => canonical_case_number(&raw),
        _ if roll_number => canonical_case_number(&raw),
        _ => None,
    }
    .unwrap_or_else(|| canonical(&raw));
    Reference {
        canonical: Some(canonical),
        scheme: scheme.unwrap_or_else(|| scheme_of(&raw)),
        kind,
        m,
        date: None,
    }
}

/// A case number after the words an order or an opinion puts before its roll
/// (`Ordonnance en référé-liberté en appel RORA 037`): `en`, `de` or `sur` and up
/// to six words, then the roll. A roll right at `p` is read first.
pub fn case_number_after_qualifier(t: &Text, p: usize) -> Option<(usize, usize)> {
    if let Some(span) = case_number_at(t, p) {
        return Some(span);
    }
    let words = t.words_from(p, 7);
    if !words
        .first()
        .is_some_and(|w| matches!(w.folded.as_str(), "en" | "de" | "sur"))
    {
        return None;
    }
    words[1..]
        .iter()
        .find_map(|w| case_number_at(t, t.skip_ws_punct(w.end)))
}

/// Roll abbreviations that open a judicial case number (`R.const. 2245`,
/// `RA 271/787-el`, `ROR 648`, `RP 839`), and the spelled-out rolls of
/// rewritten titles (`Rôle Constitutionnel 1699`).
/// Returns the span of the whole case number, roll included.
pub fn case_number_at(t: &Text, p: usize) -> Option<(usize, usize)> {
    if p > 0 && t.chars[p - 1].is_alphanumeric() {
        return None;
    }
    let roll_end = spelled_roll_end(t, p).or_else(|| abbreviated_roll_end(t, p))?;
    let mut q = roll_end;
    while q < t.len() && matches!(t.chars[q], ' ' | '.' | '-' | '/') {
        q += 1;
    }
    if !t.at(q).is_some_and(|c| c.is_ascii_digit()) {
        return None;
    }
    let (_, mut e) = read_reference(t, q)?;
    // `RP 839/RP 4719`: the number reader takes `839/RP`; the next roll starts at the slash.
    let raw = t.slice(q, e);
    if let Some(slash) = raw.rfind('/') {
        // `839 / RP`, with or without spaces around the slash.
        let tail = raw[slash + 1..].trim_start();
        let next_is_number = t.at(t.skip_ws(e)).is_some_and(|c| c.is_ascii_digit());
        if tail.starts_with(['R', 'r']) && tail.chars().all(char::is_alphabetic) && next_is_number {
            e = q + raw[..slash].trim_end().chars().count();
        }
    }
    // `Rôle Pénal 839 / Rôle Pénal 4719`: rolls chained after a slash are one case number.
    loop {
        let slash = t.skip_ws(e);
        if t.at(slash) != Some('/') {
            break;
        }
        match case_number_at(t, t.skip_ws(slash + 1)) {
            Some((_, next)) => e = next,
            None => break,
        }
    }
    Some((p, e))
}

/// `Rôle Constitutionnel`, `Rôle des Ordonnances en Référé`, …: `role` and up to six words.
fn spelled_roll_end(t: &Text, p: usize) -> Option<usize> {
    if let Some(e) = t.match_phrase(p, &["recours", "en", "annulation"]) {
        return Some(e);
    }
    t.word_is(p, "role")?;
    let words = t.words_from(p, 7);
    let mut end = words.first()?.end;
    for w in &words[1..] {
        let capital = t.chars[w.start].is_uppercase();
        let joiner = matches!(w.folded.as_str(), "des" | "du" | "d" | "en" | "de");
        if capital || joiner {
            end = w.end;
        } else {
            break;
        }
    }
    // A trailing joiner (`Rôle des`) is not part of the name.
    while let Some(w) = words.iter().rev().find(|w| w.end == end) {
        if matches!(w.folded.as_str(), "des" | "du" | "d" | "en" | "de") {
            end = words
                .iter()
                .rev()
                .find(|x| x.end < w.start)
                .map_or(w.start, |x| x.end);
        } else {
            break;
        }
    }
    (end > p + 4).then_some(end)
}

/// `R.const.`, `R const`, `RP`, `R.P.`, `ROR`, `R0R`, `RA`, `RITE`, … : `R` and up to four letters.
fn abbreviated_roll_end(t: &Text, p: usize) -> Option<usize> {
    if !matches!(t.at(p), Some('R')) {
        return None;
    }
    let f = |i: usize| t.fold.get(i).copied();
    let mut i = p + 1;
    // `R.const.` / `R const` / `R. const` / `R.Const`
    let mut j = i;
    while matches!(f(j), Some('.' | ' ')) {
        j += 1;
    }
    if t.starts_with_folded(j, "const") {
        let mut e = j + 5;
        if f(e) == Some('.') {
            e += 1;
        }
        return Some(e);
    }
    if t.starts_with_folded(j, "cont") && !t.at(j + 4).is_some_and(|c| c.is_alphabetic()) {
        // `R. cont. 2320`: the constitutional roll, with a short « cont ».
        let mut e = j + 4;
        if f(e) == Some('.') {
            e += 1;
        }
        return Some(e);
    }
    if t.starts_with_folded(j, "rev") {
        let mut e = j + 3;
        if f(e) == Some('.') {
            e += 1;
        }
        return Some(e);
    }
    let mut letters = 0;
    while letters < 4 {
        let mut k = i;
        while matches!(f(k), Some('.')) || (f(k) == Some(' ') && letters == 0 && k == i) {
            k += 1;
        }
        match t.at(k) {
            Some(c)
                if c.is_ascii_uppercase()
                    || (c == '0'
                        && letters > 0
                        && t.at(k + 1).is_some_and(|d| d.is_ascii_uppercase())) =>
            {
                letters += 1;
                i = k + 1;
            }
            _ => break,
        }
    }
    if f(i) == Some('.') {
        i += 1;
    }
    let code: String = t.chars[p..i]
        .iter()
        .filter(|c| c.is_alphanumeric())
        .collect();
    let not_a_roll = matches!(code.as_str(), "RDC" | "RCCM");
    (letters >= 1 && !not_a_roll && !t.at(i).is_some_and(|c| c.is_alphabetic())).then_some(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read the reference after the prefix of `s`.
    fn read(s: &str) -> (String, String, Status) {
        let t = Text::new(s);
        let p = t.skip_ws(prefix_at(&t, 0).expect("prefix"));
        let span = read_reference(&t, p).expect("reference");
        let r = build(&t, span, ReferenceKind::Number, None);
        (r.m.raw.unwrap(), r.canonical.unwrap(), r.m.status)
    }

    #[test]
    fn prefix_variants() {
        for s in [
            "n°24/003 du",
            "N°002 du",
            "nº24/020 du",
            "no002 du",
            "n °21 du",
            "N° 001 /CAB/MIN/2024 du",
        ] {
            let t = Text::new(s);
            assert!(prefix_at(&t, 0).is_some(), "{s}");
        }
        assert!(prefix_at(&Text::new("nos 12"), 0).is_none());
        assert!(prefix_at(&Text::new("non"), 0).is_none());
    }

    #[test]
    fn spacing_and_suffix_variants() {
        assert_eq!(read("N° 001 /CAB/MIN/2024 du").1, "001/CAB/MIN/2024");
        assert_eq!(read("n° 189 / CAB/X du").1, "189/CAB/X");
        assert_eq!(read("n° 23/14 B portant").1, "23/14B");
        assert_eq!(read("n° 23/14b portant").1, "23/14B");
        assert_eq!(read("n°083 bis/CAB/X du").1, "083BIS/CAB/X");
        assert_eq!(read("no002 du").1, "002");
        assert_eq!(read("nº24/020 du").0, "24/020");
        assert_eq!(read("n° 18/027 a été").1, "18/027");
    }

    #[test]
    fn keeps_leading_zeros() {
        assert_eq!(read("n°0007/CAB/2026 et").1, "0007/CAB/2026");
        assert_eq!(read("n°007/CAB/2026 et").1, "007/CAB/2026");
    }

    #[test]
    fn canonical_is_nfc() {
        assert_eq!(canonical("e\u{0301}/1"), "É/1");
    }

    #[test]
    fn ocr_suspects_are_kept_as_written() {
        let (raw, canon, st) = read("N° 03%/CAB/ME/MIN/I&GS/2024 du");
        assert_eq!(
            (raw.as_str(), canon.as_str(), st),
            (
                "03%/CAB/ME/MIN/I&GS/2024",
                "03%/CAB/ME/MIN/I&GS/2024",
                Status::OcrSuspected
            )
        );
        assert_eq!(
            read("N° 0.13/CAB/MIN/FINANCES/2024 du").2,
            Status::OcrSuspected
        );
        assert_eq!(
            read("N°251CAB/VPM/MININTERSEDECAC/2024 du").2,
            Status::OcrSuspected
        );
        assert_eq!(read("n° 24/08B du").2, Status::Clear);
    }

    #[test]
    fn embedded_dates() {
        assert!(has_embedded_date("085/MIN.FIN/16/06/2026"));
        assert!(!has_embedded_date("007/CAB/MIN.AT/JLB/06/2026"));
        assert!(!has_embedded_date(
            "026/CAB/MIN/EDD-NEC/MNN/TBK/BIM/pkm/03/2026"
        ));
    }

    #[test]
    fn schemes() {
        assert_eq!(scheme_of("26/017"), Scheme::Legislative);
        assert_eq!(scheme_of("24/08B"), Scheme::Legislative);
        assert_eq!(scheme_of("CAB-M/RHE/ASM/257/2026"), Scheme::Administrative);
        assert_eq!(scheme_of("61-108d"), Scheme::Historical);
        assert_eq!(scheme_of("284bis/T.P."), Scheme::Historical);
        assert_eq!(scheme_of("44"), Scheme::Other);
    }

    fn case(s: &str) -> Option<String> {
        let t = Text::new(s);
        case_number_at(&t, 0).map(|(a, b)| t.slice(a, b))
    }

    #[test]
    fn case_numbers() {
        assert_eq!(case("R.const. 2245").as_deref(), Some("R.const. 2245"));
        assert_eq!(case("R.Const.1699 du").as_deref(), Some("R.Const.1699"));
        assert_eq!(case("ROR 648 - suspension").as_deref(), Some("ROR 648"));
        assert_eq!(case("RA 271/787-el").as_deref(), Some("RA 271/787-el"));
        assert_eq!(
            case("Rôle des Ordonnances en Référé 648 - x").as_deref(),
            Some("Rôle des Ordonnances en Référé 648")
        );
        assert_eq!(
            case("Rôle Constitutionnel 1699 du").as_deref(),
            Some("Rôle Constitutionnel 1699")
        );
        assert_eq!(case("RCCM 12"), None);
        assert_eq!(case("Rôle 12"), None);
    }
}
