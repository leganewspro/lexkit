//! Record types of Annotation Specification v1 and their JSON form.
//!
//! The JSON written by serde is the record of section 3 and validates against
//! `schema/annotation.schema.v1.json`. Fields that only serve the crate
//! (catalogue keys, where the primary zone ends) are skipped on output, since
//! the schema refuses unknown properties.

use serde::{Serialize, Serializer};

use crate::lexicon::IdentityFamily;
use crate::text::Text;

/// `[start, end)` in code points of the title.
pub type Span = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Clear,
    Inferred,
    Ambiguous,
    OcrSuspected,
    Unknown,
    Absent,
}

fn span_json<S: Serializer>(span: &Option<Span>, s: S) -> Result<S::Ok, S::Error> {
    match span {
        Some((a, b)) => [a, b].serialize(s),
        None => s.serialize_none(),
    }
}

/// A piece of the title: where it is, what it says, how sure we are.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mention {
    #[serde(serialize_with = "span_json")]
    pub span: Option<Span>,
    pub raw: Option<String>,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Mention {
    pub fn at(t: &Text, s: usize, e: usize, status: Status) -> Self {
        Mention {
            span: Some((s, e)),
            raw: Some(t.slice(s, e)),
            status,
            note: None,
        }
    }

    pub fn clear(t: &Text, s: usize, e: usize) -> Self {
        Self::at(t, s, e, Status::Clear)
    }

    pub fn missing(status: Status, note: &str) -> Self {
        Mention {
            span: None,
            raw: None,
            status,
            note: Some(note.to_string()),
        }
    }

    pub fn with_note(mut self, note: &str) -> Self {
        self.note = Some(note.to_string());
        self
    }

    pub fn start(&self) -> Option<usize> {
        self.span.map(|s| s.0)
    }

    pub fn end(&self) -> Option<usize> {
        self.span.map(|s| s.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Precision {
    Day,
    Month,
    Year,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DateMention {
    #[serde(flatten)]
    pub m: Mention,
    pub iso: Option<String>,
    pub precision: Option<Precision>,
}

impl DateMention {
    pub fn absent(note: &str) -> Self {
        DateMention {
            m: Mention::missing(Status::Absent, note),
            iso: None,
            precision: None,
        }
    }

    /// The ISO date when it is a full day the title states clearly.
    pub fn day(&self) -> Option<&str> {
        (self.precision == Some(Precision::Day) && self.m.status == Status::Clear)
            .then_some(self.iso.as_deref())
            .flatten()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceKind {
    Number,
    CaseNumber,
    SequenceNumber,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scheme {
    Legislative,
    Administrative,
    Judicial,
    Historical,
    Other,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reference {
    #[serde(flatten)]
    pub m: Mention,
    pub kind: ReferenceKind,
    pub scheme: Scheme,
    pub canonical: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<DateMention>,
}

/// A type phrase and the reading made from it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TypeMention<M = Mention, R = TypeAnnotation> {
    #[serde(flatten)]
    pub m: M,
    #[serde(flatten)]
    pub reading: R,
}

/// The annotation reader's interpretation of a type phrase.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TypeAnnotation {
    pub value: Option<&'static str>,
    /// Work Type key, kept for normalisation, not in the record.
    #[serde(skip)]
    pub work_type: Option<&'static str>,
    #[serde(skip)]
    pub family: IdentityFamily,
    /// Written in the plural (« les Arrêtés interministériels »).
    #[serde(skip)]
    pub plural: bool,
}

impl TypeMention {
    pub fn unknown() -> Self {
        Self {
            m: Mention::missing(Status::Unknown, "No document type recognised"),
            reading: TypeAnnotation {
                value: None,
                work_type: None,
                family: IdentityFamily::Unknown,
                plural: false,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Primary,
    Related,
}

/// What the primary act does to a related act, in both vocabularies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relation {
    /// Value of the specification's `relations` list.
    pub spec: &'static str,
    /// Relation Type key (`data/catalogues/relation_types.toml`).
    pub relation_type: &'static str,
}

fn relations_json<S: Serializer>(rels: &[Relation], s: S) -> Result<S::Ok, S::Error> {
    let v: Vec<&str> = rels.iter().map(|r| r.spec).collect();
    v.serialize(s)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Act {
    pub act_id: String,
    pub role: Role,
    #[serde(
        serialize_with = "relations_json",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub relations: Vec<Relation>,
    #[serde(serialize_with = "span_json", skip_serializing_if = "Option::is_none")]
    pub relation_span: Option<Span>,
    pub document_type: TypeMention,
    pub references: Vec<Reference>,
    pub date: DateMention,
}

impl Act {
    pub fn spec_relations(&self) -> Vec<&'static str> {
        self.relations.iter().map(|r| r.spec).collect()
    }

    /// Canonical forms of the act's `number` references, in title order.
    pub fn numbers(&self) -> Vec<&str> {
        self.references
            .iter()
            .filter(|r| r.kind == ReferenceKind::Number)
            .filter_map(|r| r.canonical.as_deref())
            .collect()
    }

    /// The act's day: its own date, or the only date its numbers carry.
    pub fn day(&self) -> Option<&str> {
        self.date.day().or_else(|| {
            let mut days = self
                .references
                .iter()
                .filter_map(|r| r.date.as_ref().and_then(DateMention::day));
            let first = days.next()?;
            days.all(|d| d == first).then_some(first)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppliesTo {
    Primary,
    Related,
}

/// What a title says the act is about: the clause after its introducer
/// (« portant … »), the specification's `subject`. Not a legal topic or
/// classification.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SubjectClause {
    #[serde(flatten)]
    pub m: Mention,
    pub applies_to: AppliesTo,
}

/// The legal order a title belongs to: the specification's `jurisdiction`
/// field (`CD`, `CD-<province>`, `OHADA`, `INTL`, rule G10). Not a
/// Jurisdiction: that is the court, `Record::jurisdiction`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LegalOrder {
    pub value: Option<&'static str>,
    pub status: Status,
    #[serde(serialize_with = "span_json")]
    pub span: Option<Span>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PartyRole {
    Claimant,
    Respondent,
    Signatory,
    Other,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Party {
    #[serde(flatten)]
    pub m: Mention,
    pub party_role: PartyRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sufficiency {
    Sufficient,
    Partial,
    Insufficient,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Identity {
    pub basis: Vec<IdentityField>,
    pub sufficiency: Sufficiency,
}

/// A field that helps single out an act (`identity.basis`, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityField {
    Type,
    Number,
    CaseNumber,
    SequenceNumber,
    ParentContract,
    Parties,
    Date,
    /// The Jurisdiction (court) of a decision: the specification's `court`.
    #[serde(rename = "court")]
    Jurisdiction,
    /// The legal order: the specification's `jurisdiction`.
    #[serde(rename = "jurisdiction")]
    LegalOrder,
}

/// A structural marker of a title (section 4), set so the benchmark can be sliced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Flag {
    MultiNumber,
    MultiDate,
    EmbeddedDateInNumber,
    CitesOtherActs,
    NoNumber,
    NoDate,
    MalformedReference,
    OcrNoise,
    TruncatedTitle,
    ConsolidatedMention,
    RepublicationMention,
    CorrigendumMention,
    SigleClause,
    Unparseable,
    NeedsAdjudication,
}

impl Flag {
    /// The flag as the record writes it (`multi_number`).
    pub fn as_str(self) -> &'static str {
        match self {
            Flag::MultiNumber => "multi_number",
            Flag::MultiDate => "multi_date",
            Flag::EmbeddedDateInNumber => "embedded_date_in_number",
            Flag::CitesOtherActs => "cites_other_acts",
            Flag::NoNumber => "no_number",
            Flag::NoDate => "no_date",
            Flag::MalformedReference => "malformed_reference",
            Flag::OcrNoise => "ocr_noise",
            Flag::TruncatedTitle => "truncated_title",
            Flag::ConsolidatedMention => "consolidated_mention",
            Flag::RepublicationMention => "republication_mention",
            Flag::CorrigendumMention => "corrigendum_mention",
            Flag::SigleClause => "sigle_clause",
            Flag::Unparseable => "unparseable",
            Flag::NeedsAdjudication => "needs_adjudication",
        }
    }
}

/// Allocates the ids of the acts of one title: the primary act is `a1`, and
/// each related act takes the next number in reading order.
#[derive(Debug)]
pub struct ActIds(usize);

impl Default for ActIds {
    fn default() -> Self {
        ActIds(1)
    }
}

impl ActIds {
    pub fn allocate(&mut self) -> String {
        self.0 += 1;
        format!("a{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    CorpusRow,
    UserSupplied,
    Constructed,
}

/// Where a record comes from (dataset, row, corpus date): the specification's
/// `source`. Not the publisher a Work was collected from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Provenance {
    pub dataset: String,
    pub origin: Origin,
    pub row: Option<u64>,
    pub csv_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Annotation {
    pub annotator: String,
    pub review_status: &'static str,
}

/// One title, annotated (specification, section 3).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Record {
    pub spec_version: &'static str,
    pub record_id: String,
    /// Where the record comes from: the specification's `source`.
    #[serde(rename = "source")]
    pub provenance: Provenance,
    pub title: String,
    pub family: IdentityFamily,
    /// The legal order (`CD`, `OHADA`): the specification's `jurisdiction`.
    #[serde(rename = "jurisdiction")]
    pub legal_order: LegalOrder,
    /// The Jurisdiction (court) a decision names: the specification's `court`.
    #[serde(rename = "court", skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<Mention>,
    pub acts: Vec<Act>,
    /// The subject clause: the specification's `subject`.
    #[serde(rename = "subject", skip_serializing_if = "Option::is_none")]
    pub subject_clause: Option<SubjectClause>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parties: Vec<Party>,
    pub identity: Identity,
    pub flags: Vec<Flag>,
    pub annotation: Annotation,
    /// Where the identification of the primary act ends: the rest of the
    /// title is operators, cited acts and the subject.
    #[serde(skip)]
    pub head_end: usize,
    /// The key of the catalogued Jurisdiction, when the
    /// Jurisdiction's name designates one. Kept for normalisation, not in the record.
    #[serde(skip)]
    pub jurisdiction_key: Option<&'static str>,
    /// The Work Type of the Work the title names: the primary act's,
    /// or the roll a decision is filed on. Kept for normalisation, not in the record.
    #[serde(skip)]
    pub work_type: Option<&'static str>,
}

impl Record {
    pub fn primary(&self) -> Option<&Act> {
        self.acts.iter().find(|a| a.role == Role::Primary)
    }

    pub fn related(&self) -> impl Iterator<Item = &Act> {
        self.acts.iter().filter(|a| a.role == Role::Related)
    }

    pub fn has_flag(&self, f: Flag) -> bool {
        self.flags.contains(&f)
    }
}
