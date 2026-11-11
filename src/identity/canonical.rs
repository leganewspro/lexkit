//! The canonical title: one head form, the rest of the title as written.

use crate::lexicon::work_type_label;
use crate::reading::date::french;
use crate::record::{Act, ReferenceKind};
use unicode_normalization::UnicodeNormalization;

/// Tidy free text for a canonical title: NFC, straight apostrophes, single spaces.
pub(crate) fn tidy(s: &str) -> String {
    let s: String = s
        .nfc()
        .map(|c| match c {
            '’' | 'ʼ' | '‘' => '\'',
            '\u{00A0}' | '\u{202F}' => ' ',
            c => c,
        })
        .collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn head_of(primary: &Act) -> Option<String> {
    let label = primary.document_type.work_type.and_then(work_type_label)?;
    let mut head = label.to_string();
    let mut first = true;
    for r in &primary.references {
        let Some(c) = r.canonical.as_deref() else {
            continue;
        };
        head.push_str(if first { " " } else { " et " });
        match r.kind {
            ReferenceKind::Number | ReferenceKind::SequenceNumber => {
                head.push_str("n° ");
                head.push_str(c);
            }
            ReferenceKind::CaseNumber => head.push_str(&tidy(r.m.raw.as_deref().unwrap_or(c))),
        }
        if let Some(d) = r
            .date
            .as_ref()
            .and_then(|d| d.iso.as_deref())
            .and_then(french)
        {
            head.push_str(" du ");
            head.push_str(&d);
        }
        first = false;
    }
    if let Some(d) = primary.date.iso.as_deref().and_then(french) {
        head.push_str(" du ");
        head.push_str(&d);
    }
    Some(head)
}
