//! An index of known Works, read from their titles, that answers which Work a citation names.
//!
//! It follows the platform's `DbalCitedTextResolver`: a citation matches a
//! Work when its numbers and its day match. When several Works match, the
//! Work Type separates them (a citation that only says « arrêté » fits any
//! arrêté), and a citation that still fits several has no answer, because a
//! wrong relation is worse than a missing one. A joint act cited by one of
//! its numbers is found through that number.

use std::collections::HashMap;
use std::io::Read;

use serde::Serialize;

use crate::citation::Citation;
use crate::identity::{normalize, platform_fingerprint};
use crate::lexicon::work_types_compatible;
use crate::title::{parse_title, Options};

/// One Work of the index.
#[derive(Debug, Clone, Serialize)]
pub struct IndexedWork {
    pub id: String,
    pub title: String,
    /// The Work Type the corpus files it under, or the one its title names.
    pub work_type: Option<String>,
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
    by_fingerprint: HashMap<String, Vec<usize>>,
    by_number: HashMap<String, Vec<usize>>,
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
        });
        let day = rec.primary().and_then(|a| a.day());
        if let Some(fp) = &n.fingerprint {
            self.by_fingerprint.entry(fp.clone()).or_default().push(i);
        }
        if n.numbers.len() > 1 {
            for num in &n.numbers {
                if let Some(fp) = platform_fingerprint(&[num], day) {
                    self.by_number.entry(fp).or_default().push(i);
                }
            }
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

    fn narrow(&self, found: &[usize], work_type: Option<&str>) -> Vec<usize> {
        let mut ids: Vec<usize> = found.to_vec();
        ids.dedup();
        if ids.len() > 1 {
            if let Some(wt) = work_type {
                ids.retain(|&i| {
                    self.works[i]
                        .work_type
                        .as_deref()
                        .is_some_and(|w| work_types_compatible(w, wt))
                });
            }
        }
        ids
    }

    /// The Work a citation names, by numbers and day, then Work Type.
    pub fn resolve(&self, c: &Citation) -> (CitationResolution, Option<&IndexedWork>) {
        if let Some(id) = &c.linked_work_id {
            let found = self.works.iter().find(|w| w.id.eq_ignore_ascii_case(id));
            return (CitationResolution::Resolved, found);
        }
        let Some(fp) = &c.fingerprint else {
            return (CitationResolution::NotIdentifiable, None);
        };
        let found = self.by_fingerprint.get(fp).or_else(|| {
            (c.numbers.len() == 1)
                .then(|| self.by_number.get(fp))
                .flatten()
        });
        let Some(found) = found else {
            return (CitationResolution::Unknown, None);
        };
        match self.narrow(found, c.work_type).as_slice() {
            [i] => (CitationResolution::Resolved, Some(&self.works[*i])),
            [] => (CitationResolution::Unknown, None),
            _ => (CitationResolution::Ambiguous, None),
        }
    }

    /// Resolve every citation in place.
    pub fn resolve_all(&self, cites: &mut [Citation]) {
        for c in cites.iter_mut() {
            if let (CitationResolution::Resolved, Some(w)) = self.resolve(c) {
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
