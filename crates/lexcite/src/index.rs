//! An index of known Works, read from their titles, that answers which Work a citation names.
//!
//! A citation matches a Work when one of the identity keys it can have is a key of the Work's title
//! (`Normalized::keys`): the numbers and the day, with a Work Type the cited type can designate. A
//! joint act cited by one of its numbers is found through that number's key. A citation that fits
//! several Works has no answer, because a wrong relation is worse than a missing one.

use std::collections::HashMap;
use std::io::Read;

use serde::Serialize;

use crate::citation::Citation;
use crate::identity::normalize;
use crate::title::{parse_title, Options};

/// One Work of the index.
#[derive(Debug, Clone, Serialize)]
pub struct IndexedWork {
    pub id: String,
    pub title: String,
    /// The Work Type the corpus files it under, or the one its title names.
    pub work_type: Option<String>,
    /// The strict identity key of the title, when it has one.
    #[serde(skip)]
    pub key: Option<String>,
}

/// Whether a citation found its Work, and why not when it did not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CitationResolution {
    Resolved,
    /// No number or no day: nothing to match on.
    NotIdentifiable,
    /// No Work of the index has these numbers and this day.
    Unknown,
    /// Several Works fit, even after the Work Type.
    Ambiguous,
}

#[derive(Debug, Default)]
pub struct WorkIndex {
    works: Vec<IndexedWork>,
    by_key: HashMap<String, Vec<usize>>,
}

impl WorkIndex {
    pub fn len(&self) -> usize {
        self.works.len()
    }

    pub fn is_empty(&self) -> bool {
        self.works.is_empty()
    }

    pub fn work(&self, i: usize) -> &IndexedWork {
        &self.works[i]
    }

    /// Add a Work by its title. `work_type` is the corpus Work Type when known.
    pub fn add(&mut self, id: &str, title: &str, work_type: Option<&str>, opts: &Options) {
        let rec = parse_title(title, opts);
        let n = normalize(&rec);
        let i = self.works.len();
        self.works.push(IndexedWork {
            id: id.to_string(),
            title: title.to_string(),
            work_type: work_type
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| n.work_type.map(str::to_string)),
            key: n.key.clone(),
        });
        for key in n.keys.iter().chain(&n.loose_keys) {
            self.by_key.entry(key.clone()).or_default().push(i);
        }
    }

    /// Read the dataset CSV (`id`, `title`, and optionally `type`, `kind`, `jurisdiction`).
    pub fn from_csv<R: Read>(reader: R) -> Result<Self, csv::Error> {
        let mut rdr = csv::Reader::from_reader(reader);
        let headers = rdr.headers()?.clone();
        let col = |name: &str| headers.iter().position(|h| h.eq_ignore_ascii_case(name));
        let (id, title) = (col("id"), col("title"));
        let (ty, kind, juris) = (col("type"), col("kind"), col("jurisdiction"));
        let mut index = WorkIndex::default();
        for (row, rec) in rdr.records().enumerate() {
            let rec = rec?;
            let get = |c: Option<usize>| c.and_then(|c| rec.get(c)).filter(|s| !s.is_empty());
            let Some(t) = get(title) else { continue };
            let opts = Options {
                row: Some(row as u64 + 1),
                jurisdiction: get(juris).map(str::to_string),
                work_kind: get(kind).map(str::to_string),
                ..Options::default()
            };
            let id = get(id).map_or_else(|| format!("row-{}", row + 1), str::to_string);
            index.add(&id, t, get(ty), &opts);
        }
        Ok(index)
    }

    /// The Work a citation names, by its identity keys.
    pub fn resolve(&self, c: &Citation) -> (CitationResolution, Option<&IndexedWork>) {
        self.resolve_from(c, None)
    }

    /// The Works a citing Work cannot cite: itself, and every record of the index with its strict
    /// identity key, which the catalogue holds as the same act.
    fn same_act(&self, source: Option<&str>) -> Vec<usize> {
        let Some(source) = source else {
            return Vec::new();
        };
        let own: Vec<usize> = (0..self.works.len())
            .filter(|&i| self.works[i].id.eq_ignore_ascii_case(source))
            .collect();
        let keys: Vec<&str> = own
            .iter()
            .filter_map(|&i| self.works[i].key.as_deref())
            .collect();
        (0..self.works.len())
            .filter(|&i| {
                own.contains(&i)
                    || self.works[i]
                        .key
                        .as_deref()
                        .is_some_and(|k| keys.contains(&k))
            })
            .collect()
    }

    /// The Work a citation of the Work `source` names. The citing Work and the records that share its
    /// strict identity key are never candidates.
    pub fn resolve_from(
        &self,
        c: &Citation,
        source: Option<&str>,
    ) -> (CitationResolution, Option<&IndexedWork>) {
        let excluded = self.same_act(source);
        if let Some(id) = &c.linked_work_id {
            let found = self.works.iter().find(|w| w.id.eq_ignore_ascii_case(id));
            return (CitationResolution::Resolved, found);
        }
        if c.keys.is_empty() && c.loose_keys.is_empty() {
            return (CitationResolution::NotIdentifiable, None);
        }
        let found = |keys: &[String]| -> Vec<usize> {
            let mut found: Vec<usize> = keys
                .iter()
                .filter_map(|k| self.by_key.get(k))
                .flatten()
                .copied()
                .collect();
            found.sort_unstable();
            found.dedup();
            found.retain(|i| !excluded.contains(i));
            found
        };
        // The keys of the cited type first; a text of another type with the same numbers and day only
        // when exactly one text has them, since a wrong relation is worse than a missing one.
        let strict = found(&c.keys);
        let found = if strict.is_empty() {
            found(&c.loose_keys)
        } else {
            strict
        };
        match found.as_slice() {
            [] => (CitationResolution::Unknown, None),
            [i] => (CitationResolution::Resolved, Some(&self.works[*i])),
            _ => (CitationResolution::Ambiguous, None),
        }
    }

    /// Resolve every citation in place.
    pub fn resolve_all(&self, cites: &mut [Citation]) {
        self.resolve_all_from(cites, None);
    }

    /// Resolve every citation of the Work `source` in place.
    pub fn resolve_all_from(&self, cites: &mut [Citation], source: Option<&str>) {
        for c in cites.iter_mut() {
            if let (CitationResolution::Resolved, Some(w)) = self.resolve_from(c, source) {
                c.resolved_work_id = Some(w.id.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citation::{scan, Statement};

    fn index() -> WorkIndex {
        let csv = "id,kind,type,title\n\
            w1,normative-act,law,Loi n° 17/001 du 08 février 2017 fixant les règles applicables à la sous-traitance\n\
            w2,normative-act,interministerial-order,Arrêté interministériel n° 002/CAB/MIN/ECN-T/2013 et n° 924/CAB/MIN/FINANCES/2013 du 5 août 2013 portant x\n\
            w3,normative-act,decree,Décret n° 13/056 du 21 octobre 2013 portant statut\n\
            w4,normative-act,ordinance,Ordonnance n° 13/056 du 21 octobre 2013 portant nomination\n";
        WorkIndex::from_csv(csv.as_bytes()).unwrap()
    }

    #[test]
    fn a_work_never_cites_itself_or_a_record_with_its_key() {
        let csv = "id,kind,type,title\n\
            j1,case-law,judgment,Monsieur X C/ Monsieur Y –Arrêt n°121/2023 du 25 mai 2023\n\
            j2,case-law,judgment,Monsieur X C/ Monsieur Y –Arrêt n°121/2023 du 25 mai 2023\n\
            j3,case-law,judgment,Société Z C/ Société W –Arrêt n°114/2023 du 25 mai 2023\n";
        let idx = WorkIndex::from_csv(csv.as_bytes()).unwrap();
        let own = scan("Arrêt N° 121/2023 du 25 mai 2023", Statement::Text);
        assert_eq!(idx.resolve(&own[0]).0, CitationResolution::Ambiguous);
        // Without the citing record, its duplicate would be the only candidate left.
        let (r, w) = idx.resolve_from(&own[0], Some("j1"));
        assert_eq!(
            (r, w.map(|w| w.id.as_str())),
            (CitationResolution::Unknown, None)
        );
        let other = scan("Arrêt N° 114/2023 du 25 mai 2023", Statement::Text);
        assert_eq!(
            idx.resolve_from(&other[0], Some("j1"))
                .1
                .map(|w| w.id.as_str()),
            Some("j3")
        );
    }

    #[test]
    fn resolves_by_number_and_day() {
        let idx = index();
        let mut c = scan(
            "modifiant la loi n°17/001 du 08 février 2017",
            Statement::Text,
        );
        idx.resolve_all(&mut c);
        assert_eq!(c[0].resolved_work_id.as_deref(), Some("w1"));
    }

    #[test]
    fn a_joint_act_is_found_by_one_of_its_numbers() {
        let idx = index();
        let c = scan(
            "Vu l'Arrêté interministériel n° 924/CAB/MIN/FINANCES/2013 du 5 août 2013",
            Statement::Text,
        );
        assert_eq!(idx.resolve(&c[0]).1.map(|w| w.id.as_str()), Some("w2"));
    }

    #[test]
    fn the_work_type_separates_same_numbers_and_an_unknown_type_does_not_guess() {
        let idx = index();
        let c = scan("Vu le Décret n° 13/056 du 21 octobre 2013", Statement::Text);
        assert_eq!(idx.resolve(&c[0]).1.map(|w| w.id.as_str()), Some("w3"));
        let c = scan(
            "Vu la Constitution et le texte n° 13/056 du 21 octobre 2013",
            Statement::Text,
        );
        assert!(c
            .iter()
            .all(|x| x.numbers.is_empty() || idx.resolve(x).0 != CitationResolution::Resolved));
    }
}
