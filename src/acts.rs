//! Reading one named act: its kind, its numbers and its dates.
//!
//! The title parser and the citation scanner both name acts the same way
//! (`l'Arrêté ministériel n° 026/… du 16 avril 2026`), so they share this
//! reader. It knows the identification zone of an act and rules G2, G3, G5
//! and U5; it does not know what the act is to the text around it.

use crate::date::{ambiguous, parse_dated_by};
use crate::lexicon::{
    DocumentKind, Family, Operator, ABBREVIATED_KINDS, BARE_ORDER, DETERMINERS, INTRODUCERS,
    JUDICIAL_KINDS, NORMATIVE_KINDS, OPERATORS,
};
use crate::model::*;
use crate::reference::{build, prefix_at, read_reference};
use crate::text::{is_apostrophe, Text};

/// Which list of kinds applies: in a judicial title `Ordonnance` is an order of a court.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindContext {
    Normative,
    Judicial,
}

fn doc_type(t: &Text, s: usize, e: usize, k: &DocumentKind) -> DocType {
    DocType {
        m: Mention::clear(t, s, e),
        value: Some(k.spec),
        work_type: Some(k.work_type),
        family: k.family,
        plural: !k.words.is_empty() && t.match_phrase(s, k.words) != Some(e),
    }
}

/// The words of a kind at `p`, singular or plural: « les Arrêtés
/// interministériels n° … » names one joint act like « l'Arrêté interministériel ».
fn match_kind_words(t: &Text, p: usize, words: &[&str]) -> Option<usize> {
    let ws = t.words_from(p, words.len());
    let fits = |w: &str, k: &str| w == k || (k.len() > 2 && w.strip_suffix('s') == Some(k));
    (ws.len() == words.len() && ws.iter().zip(words).all(|(w, k)| fits(&w.folded, k)))
        .then(|| ws.last().map(|w| w.end))
        .flatten()
}

/// The kind of act named at `p`, if any.
pub fn match_type(t: &Text, p: usize, ctx: KindContext) -> Option<DocType> {
    let p = t.skip_ws(p);
    if p > 0 && t.chars[p - 1].is_alphanumeric() {
        return None;
    }
    // A judicial title reads its own list and the finer judicial kinds of the
    // normative list (`Ordonnance de référé`, `Arrêt de la Cour constitutionnelle`).
    let candidates: Box<dyn Iterator<Item = &DocumentKind>> = match ctx {
        KindContext::Normative => Box::new(NORMATIVE_KINDS.iter()),
        KindContext::Judicial => Box::new(
            JUDICIAL_KINDS.iter().chain(
                NORMATIVE_KINDS
                    .iter()
                    .filter(|k| k.family == Family::Judicial),
            ),
        ),
    };
    // The longest phrase wins: `loi de finances rectificative` over `loi de finances`.
    let longest = candidates
        .filter_map(|k| match_kind_words(t, p, k.words).map(|e| (e, k)))
        .max_by_key(|(e, _)| *e);
    if let Some((e, k)) = longest {
        return Some(doc_type(t, p, e, k));
    }
    if ctx == KindContext::Normative {
        for (abbr, k) in ABBREVIATED_KINDS {
            let n = abbr.chars().count();
            if t.starts_with_folded(p, abbr) && !t.at(p + n).is_some_and(|c| c.is_alphabetic()) {
                return Some(doc_type(t, p, p + n, k));
            }
        }
        let e = t.word_is(p, "arrete")?;
        let mut dt = doc_type(t, p, e, &BARE_ORDER);
        dt.m.status = Status::Ambiguous;
        dt.m.note = Some("Arrêté without ministériel, interministériel or provincial.".into());
        return Some(dt);
    }
    None
}

/// References and dates read in one identification zone.
pub struct Zone {
    pub refs: Vec<Span>,
    /// Each date with the index of the number it follows (None: before any number).
    pub dates: Vec<(Option<usize>, DateMention)>,
    pub end: usize,
}

fn starts_digit(t: &Text, p: usize) -> bool {
    t.at(p).is_some_and(|c| c.is_ascii_digit())
}

/// Numbers and dates of one act, from `pos` (just after its type words).
pub fn parse_zone(t: &Text, mut pos: usize) -> Zone {
    let mut refs = Vec::new();
    let mut dates = Vec::new();
    // `Arrêté ministériel° 409`: a stray degree sign stands for `n°`.
    if matches!(t.at(pos), Some('°' | 'º')) {
        pos += 1;
    }
    // After `et`, a number may follow without its prefix (`n° 002/CAB et 924/CAB`).
    let mut joined = false;
    loop {
        let after_et = std::mem::take(&mut joined);
        let p = t.skip_ws(pos);
        if let Some(after) = prefix_at(t, p) {
            if let Some(span) = read_reference(t, t.skip_ws(after)) {
                refs.push(span);
                pos = span.1;
            } else {
                pos = after;
            }
        } else if (refs.is_empty() && starts_digit(t, p))
            || (after_et && t.at(p).is_some_and(|c| c.is_ascii_alphanumeric()))
        {
            if let Some(span) = read_reference(t, p) {
                refs.push(span);
                pos = span.1;
            }
        }
        if let Some((d, e)) = parse_dated_by(t, pos) {
            dates.push((refs.len().checked_sub(1), d));
            pos = e;
        } else if !refs.is_empty() && refs.last().is_some_and(|r| r.1 == pos) {
            // `n° 068/2003 3 avril 2003`: a date right after the number, without `du`.
            let q = t.skip_ws(pos);
            if let Some((d, e)) = (q > pos).then(|| crate::date::parse_date(t, q)).flatten() {
                if d.precision == Some(crate::model::Precision::Day) {
                    dates.push((refs.len().checked_sub(1), d));
                    pos = e;
                }
            }
        }
        // `n° A, n° B` and `N° A N° B` list more numbers of the same act.
        let q = t.skip_ws_punct(pos);
        if !refs.is_empty()
            && q > pos
            && prefix_at(t, q).is_some()
            && !t.chars[pos..q].contains(&'-')
        {
            pos = q;
            continue;
        }
        // `et n° …` continues the same act (G2). So does `et 924/CAB/…`, a
        // second office number written without its prefix.
        if let Some(e) = t.word_is(t.skip_ws_punct(pos), "et") {
            let q = t.skip_ws(e);
            if prefix_at(t, q).is_some() {
                pos = e;
                continue;
            }
            let numbered = |c: char| c.is_ascii_digit() || c.is_ascii_uppercase();
            if !refs.is_empty() && t.at(q).is_some_and(numbered) {
                if let Some(span) = read_reference(t, q) {
                    let raw = t.slice(span.0, span.1);
                    if raw.contains('/') && raw.chars().any(|c| c.is_ascii_digit()) {
                        pos = e;
                        joined = true;
                        continue;
                    }
                }
            }
        }
        break;
    }
    Zone {
        refs,
        dates,
        end: pos,
    }
}

/// What a zone gives an act.
pub struct Assembled {
    pub references: Vec<Reference>,
    pub date: DateMention,
    pub multi_date: bool,
}

/// Turn a zone into references plus the act-level date (rule G3).
pub fn assemble(t: &Text, zone: Zone, kind: ReferenceKind, scheme: Option<Scheme>) -> Assembled {
    let mut refs: Vec<Reference> = zone
        .refs
        .iter()
        .map(|&s| build(t, s, kind, scheme))
        .collect();
    let n = refs.len();
    let mut multi_date = false;
    let date = match zone.dates.len() {
        0 => DateMention::absent("The title gives no date for this act."),
        1 => {
            let (idx, d) = zone.dates.into_iter().next().unwrap();
            if idx.is_none() || idx == Some(n - 1) {
                d
            } else {
                ambiguous(
                    d,
                    "The only date follows a number that is not the last one.",
                )
            }
        }
        _ => {
            for (idx, d) in zone.dates {
                if let Some(i) = idx {
                    refs[i].date = Some(d);
                }
            }
            multi_date = true;
            DateMention::absent(
                "Each number carries its own date. No single date applies to the whole act.",
            )
        }
    };
    Assembled {
        references: refs,
        date,
        multi_date,
    }
}

fn match_op(t: &Text, p: usize) -> Option<(&'static Operator, usize)> {
    let p = t.skip_ws(p);
    OPERATORS
        .iter()
        .filter_map(|o| t.match_phrase(p, o.words).map(|e| (o, e)))
        .max_by_key(|(_, e)| *e)
}

/// An operator at `p` followed by a named act (« abrogeant le décret n° … »),
/// as opposed to one that opens a subject (« et portant création du comité »).
fn cites_act_at(t: &Text, p: usize) -> bool {
    parse_ops(t, p).is_some_and(|(_, _, after)| read_named_act(t, after).is_some())
}

/// Operator phrase at `p`: relations, span of the operator words, and where the cited act starts.
pub fn parse_ops(t: &Text, p: usize) -> Option<(Vec<Relation>, Span, usize)> {
    let start = t.skip_ws(p);
    let (o, mut last_end) = match_op(t, start)?;
    let mut rels = vec![Relation {
        spec: o.spec,
        relation_type: o.relation_type,
    }];
    // `modifiant et complétant`, `modifiant, complétant`
    loop {
        let q = t.skip_ws(last_end);
        let after_join = if t.at(q) == Some(',') {
            Some(q + 1)
        } else {
            t.word_is(q, "et")
        };
        let Some(e) = after_join else { break };
        let Some((o2, e2)) = match_op(t, e) else {
            break;
        };
        if !rels.iter().any(|r| r.spec == o2.spec) {
            rels.push(Relation {
                spec: o2.spec,
                relation_type: o2.relation_type,
            });
        }
        last_end = e2;
    }
    // Swallow `de`, `du`, `des`, `d'` after `portant modification` and similar.
    let mut after = last_end;
    for w in ["de", "du", "des", "d"] {
        if let Some(e) = t.word_is(after, w) {
            after = if t.at(e).is_some_and(is_apostrophe) {
                e + 1
            } else {
                e
            };
            break;
        }
    }
    Some((rels, (start, last_end), after))
}

pub fn skip_determiners(t: &Text, mut p: usize) -> usize {
    loop {
        let q = t.skip_ws(p);
        match DETERMINERS.iter().find_map(|d| t.word_is(q, d)) {
            Some(e) => {
                p = if t.at(e).is_some_and(is_apostrophe) {
                    e + 1
                } else {
                    e
                }
            }
            None => return q,
        }
    }
}

/// An act named at `p` (after determiners): its type and zone, or nothing.
pub fn read_named_act(t: &Text, p: usize) -> Option<(Option<DocType>, Zone)> {
    let p = skip_determiners(t, p);
    let dt = match_type(t, p, KindContext::Normative);
    let type_end = dt.as_ref().and_then(|d| d.m.end()).unwrap_or(p);
    let zone = parse_zone(t, type_end);
    // A plural kind with no number or date is a common noun (« portant
    // approbation des décisions de l'assemblée générale »), not an act.
    let dt = dt.filter(|d| !(d.plural && zone.refs.is_empty() && zone.dates.is_empty()));
    if dt.is_none() && zone.refs.is_empty() {
        return None;
    }
    Some((dt, zone))
}

/// Related acts after an operator. Returns the acts and where they end.
pub fn parse_related(
    t: &Text,
    rels: Vec<Relation>,
    op_span: Span,
    mut pos: usize,
    next_id: &mut usize,
) -> (Vec<Act>, usize) {
    let mut acts = Vec::new();
    while let Some((dt, zone)) = read_named_act(t, pos) {
        pos = zone.end;
        let a = assemble(t, zone, ReferenceKind::Number, None);
        *next_id += 1;
        acts.push(Act {
            act_id: format!("a{next_id}"),
            role: Role::Related,
            relations: rels.clone(),
            relation_span: Some(op_span),
            document_type: dt.unwrap_or_else(DocType::unknown),
            references: a.references,
            date: a.date,
        });
        // `… et la loi n° …` cites a second act with the same operation.
        match t.word_is(t.skip_ws_punct(pos), "et") {
            Some(e) if match_type(t, skip_determiners(t, e), KindContext::Normative).is_some() => {
                pos = e;
            }
            _ => break,
        }
    }
    (acts, pos)
}

/// In a primary subject, an operator introduced by `et` or `,` (G8). Returns (cut, operator start).
pub fn embedded_operator(t: &Text, from: usize) -> Option<(usize, usize)> {
    let mut i = from;
    while i < t.len() {
        if t.chars[i] == ',' && cites_act_at(t, i + 1) {
            return Some((i, t.skip_ws(i + 1)));
        }
        if let Some(we) = t.word_end(i) {
            if t.folded(i, we) == "et" && cites_act_at(t, we) {
                return Some((i, t.skip_ws(we)));
            }
            i = we;
        } else {
            i += 1;
        }
    }
    None
}

/// Words that end the name of an act before its date: the name is over.
const NAME_STOPS: &[&str] = &[
    "tel",
    "telle",
    "tels",
    "telles",
    "ainsi",
    "notamment",
    "specialement",
];

/// Whether the act named at `p` is what another act is attached to: it follows
/// « à la », « à l' », « au » or « aux » (« Protocole à la Charte », « Avenant au
/// contrat »). The date after such a name dates the enclosing act.
pub fn attached_at(t: &Text, p: usize) -> bool {
    let words: Vec<String> = t.fold[p.saturating_sub(12)..p]
        .iter()
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    matches!(
        words
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice(),
        [.., "a", "la" | "l"] | [.., "au" | "aux"]
    )
}

/// Words that describe a convention or a treaty inside its name (« Convention
/// sur les privilèges… », « Traité relatif à l'OHADA… »). They introduce a
/// subject elsewhere, but here the date still follows the name.
const NAME_DESCRIBERS: &[&str] = &[
    "relatif",
    "relative",
    "relatifs",
    "relatives",
    "sur",
    "pour",
    "concernant",
];

/// Participles that introduce how an instrument was made, before its date
/// (« adoptée du 18 avril 1961 », « signé à Port-Louis le 17 octobre 1993 »).
const MAKING: &[&str] = &[
    "adopte", "adoptee", "adoptes", "adoptees", "signe", "signee", "signes", "signees", "conclu",
    "conclue", "conclus", "conclues", "fait", "faite", "faits", "faites", "ouvert", "ouverte",
    "ouverts", "ouvertes",
];

/// A date written after the name of an act (« la Convention du caissier de
/// l'État du 20 janvier 2004 », « la Constitution de la République
/// démocratique du Congo du 18 février 2006 »). The name runs at most
/// twenty-four words from `from`. It may hold an acronym in brackets
/// (« (OHADA) »), a comma before its date (« …, du 13 février 1946 ») and a
/// participle of making (« signé à Port-Louis le 17 octobre 1993 »), after
/// which « le » also introduces the date. It stops at other punctuation, a
/// subject introducer, « tel que », another act or a number.
pub fn date_after_name(t: &Text, from: usize) -> Option<(DateMention, usize)> {
    let mut p = from;
    let mut made = false;
    // Through an attached act (« Protocole additionnel aux Conventions de Genève
    // du 12 août 1949 relatif … du 8 juin 1977 »), the first date may be that
    // act's own: it is kept only when no later date dates the enclosing act.
    let mut through_attached = false;
    let mut held: Option<(DateMention, usize)> = None;
    let word_at = |q: usize| t.word_end(q).map(|we| (we, t.folded(q, we)));
    for _ in 0..24 {
        let mut q = t.skip_ws(p);
        let Some(c) = t.at(q) else { break };
        if c == '(' {
            // An acronym in brackets belongs to the name.
            let Some(close) = (q + 1..(q + 40).min(t.len())).find(|&i| t.chars[i] == ')') else {
                break;
            };
            if t.chars[q + 1..close].contains(&'(') {
                break;
            }
            p = close + 1;
            continue;
        }
        if c == ',' {
            // A comma ends the name unless its date or a participle of making follows.
            let r = t.skip_ws(q + 1);
            let next = word_at(r).map(|(_, w)| w);
            let dated = parse_dated_by(t, r).is_some();
            if !dated && !next.as_deref().is_some_and(|w| MAKING.contains(&w)) {
                break;
            }
            q = r;
        } else if matches!(c, ';' | ':' | ')' | '«' | '»' | '.' | '-' | '–' | '—') {
            break;
        }
        let Some((we, w)) = word_at(q) else { break };
        let found = parse_dated_by(t, q).or_else(|| {
            (made && w == "le")
                .then(|| crate::date::parse_date(t, t.skip_ws(we)))
                .flatten()
        });
        if let Some((d, end)) = found {
            if through_attached && held.is_none() {
                held = Some((d, end));
                p = end;
                continue;
            }
            return Some((d, end));
        }
        if MAKING.contains(&w.as_str()) {
            made = true;
        } else if let Some(inner) = match_type(t, q, KindContext::Normative) {
            // « Protocole à la Charte africaine … du 11 juillet 2003 »: the act the
            // instrument is attached to is part of its name. Any other act ends it.
            if !attached_at(t, q) {
                break;
            }
            through_attached = true;
            p = inner.m.end().unwrap_or(we);
            continue;
        } else if (INTRODUCERS.contains(&w.as_str()) && !NAME_DESCRIBERS.contains(&w.as_str()))
            || NAME_STOPS.contains(&w.as_str())
            || prefix_at(t, q).is_some()
        {
            break;
        }
        p = if t.at(we).is_some_and(is_apostrophe) {
            we + 1
        } else {
            we
        };
    }
    held
}
