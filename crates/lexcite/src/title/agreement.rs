//! Agreements: an avenant's parent contract and the parties of a protocol.

use crate::reading::operator::skip_determiners;

use crate::reading::document_type::{match_type, TypeContext};
use crate::reading::reference::prefix_at;
use crate::reading::zone::{assemble, parse_zone};
use crate::record::{
    Act, ActIds, Mention, Party, PartyRole, ReferenceKind, Relation, Role, SubjectClause,
};
use crate::text::Text;

/// An avenant's parent contract (`Avenant n°1 au contrat … n°010/11`), a related act it amends.
pub(crate) fn parent_contract(t: &Text, zone_end: usize, ids: &mut ActIds) -> Option<(Act, usize)> {
    let p = t.skip_ws_punct(zone_end);
    let q = t
        .word_is(p, "au")
        .or_else(|| t.word_is(p, "aux"))
        .or_else(|| t.word_is(p, "a").map(|e| skip_determiners(t, e)))?;
    let dt = match_type(t, q, TypeContext::Normative).filter(|d| {
        matches!(
            d.reading.value,
            Some("contrat" | "convention" | "accord" | "protocole_accord")
        )
    })?;
    let type_end = dt.m.end()?;
    let numbered = (type_end..t.len()).find(|&i| prefix_at(t, i).is_some());
    let zone = parse_zone(t, numbered.unwrap_or(type_end));
    let end = zone.end;
    let a = assemble(t, zone, ReferenceKind::Number, None);
    let act = Act {
        act_id: ids.allocate(),
        role: Role::Related,
        relations: vec![Relation {
            spec: "amends",
            relation_type: "amends",
        }],
        relation_span: None,
        document_type: dt,
        references: a.references,
        date: a.date,
    };
    Some((act, end))
}

/// `entre A et B`: the two signatories of an agreement.
pub(crate) fn parties(t: &Text, s: &SubjectClause) -> Option<Vec<Party>> {
    let (ss, se) = s.m.span?;
    let e = t.word_is(ss, "entre")?;
    let ps = t.skip_ws(e);
    let mut i = ps;
    while i < se {
        if let Some(we) = t.word_end(i) {
            if t.folded(i, we) == "et" {
                let s2 = t.skip_ws(we);
                return Some(vec![
                    Party {
                        m: Mention::clear(t, ps, t.trim_end(ps, i)),
                        party_role: PartyRole::Signatory,
                    },
                    Party {
                        m: Mention::clear(t, s2, se),
                        party_role: PartyRole::Signatory,
                    },
                ]);
            }
            i = we;
        } else {
            i += 1;
        }
    }
    None
}
