//! Operators: what the primary act of a title does to the act it names next.

use super::{op, Operator};

/// The Relation Types of the platform (`RelationType` in the Corpus domain).
/// Every operator, and every relation phrase of citation detection, names one.
pub const PLATFORM_RELATION_TYPES: &[&str] = &[
    "cites",
    "amends",
    "partially-amends",
    "repeals",
    "partially-repeals",
    "implements",
    "applies",
    "ratifies",
    "based-on",
    "interprets",
    "consolidates",
    "replaces",
];

/// Operators linking the primary act to a related act (rule G1, section 4).
///
/// An operator only names a relation when an act follows it. Many open a
/// subject as well (« portant création de la commission… »); the parser then
/// reads them as the subject's introducer. `modifiant et complétant` is not
/// listed: the parser joins `modifiant` and `complétant` and keeps both
/// relations, as EC06 requires.
pub const OPERATORS: &[Operator] = &[
    // Application and execution.
    op(
        &["portant", "mesures", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["portant", "mesures", "d", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["portant", "mesure", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["portant", "mesure", "d", "execution"],
        "implements",
        "implements",
    ),
    op(&["portant", "application"], "implements", "implements"),
    op(&["portant", "execution"], "implements", "implements"),
    op(
        &["fixant", "les", "modalites", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["fixant", "les", "modalites", "d", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["fixant", "la", "modalite", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["fixant", "la", "modalite", "d", "execution"],
        "implements",
        "implements",
    ),
    op(&["pris", "en", "application"], "implements", "implements"),
    op(&["prise", "en", "application"], "implements", "implements"),
    op(&["prises", "en", "application"], "implements", "implements"),
    op(&["pris", "en", "execution"], "implements", "implements"),
    op(&["prise", "en", "execution"], "implements", "implements"),
    op(&["prises", "en", "execution"], "implements", "implements"),
    op(
        &["pris", "pour", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["prise", "pour", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["prises", "pour", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["pris", "pour", "l", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["prise", "pour", "l", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["prises", "pour", "l", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["relatif", "a", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["relative", "a", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["relatifs", "a", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["relatives", "a", "l", "application"],
        "implements",
        "implements",
    ),
    // Transposition of directives and supranational law.
    op(&["portant", "transposition"], "transposes", "implements"),
    op(
        &["portant", "mesures", "de", "transposition"],
        "transposes",
        "implements",
    ),
    op(&["transposant"], "transposes", "implements"),
    // Modification, revision, recasting and rectification.
    op(&["portant", "modification"], "amends", "amends"),
    op(&["portant", "revision"], "amends", "amends"),
    op(&["portant", "rectification"], "amends", "amends"),
    op(&["portant", "refonte"], "amends", "replaces"),
    op(&["portant", "reformation"], "amends", "amends"),
    op(&["modifiant"], "amends", "amends"),
    op(&["rectifiant"], "amends", "amends"),
    op(&["revisant"], "amends", "amends"),
    op(&["reformant"], "amends", "amends"),
    // Completion.
    op(&["portant", "complement"], "completes", "amends"),
    op(&["completant"], "completes", "amends"),
    // Repeal, suppression and lapse.
    op(&["portant", "abrogation"], "repeals", "repeals"),
    op(&["abrogeant"], "repeals", "repeals"),
    op(&["supprimant"], "repeals", "repeals"),
    op(&["portant", "caducite"], "repeals", "repeals"),
    op(&["constatant", "la", "caducite"], "repeals", "repeals"),
    // Withdrawal and annulment.
    op(&["portant", "retrait"], "withdraws", "repeals"),
    op(&["rapportant"], "withdraws", "repeals"),
    op(&["portant", "annulation"], "withdraws", "repeals"),
    op(&["annulant"], "withdraws", "repeals"),
    // Prorogation, renewal and extension.
    op(&["portant", "prorogation"], "extends", "amends"),
    op(&["prorogeant"], "extends", "amends"),
    op(&["portant", "reconduction"], "extends", "amends"),
    op(&["reconduisant"], "extends", "amends"),
    op(&["portant", "renouvellement"], "extends", "amends"),
    op(&["renouvelant"], "extends", "amends"),
    op(&["portant", "extension"], "extends", "amends"),
    op(&["etendant"], "extends", "amends"),
    // Replacement and substitution.
    op(&["portant", "remplacement"], "other", "replaces"),
    op(&["remplacant"], "other", "replaces"),
    op(&["portant", "substitution"], "other", "replaces"),
    op(&["substituant"], "other", "replaces"),
    // A merged act is replaced by the act that merges it.
    op(&["fusionnant"], "other", "replaces"),
    // Ratification, accession, approval and signature.
    op(&["portant", "ratification"], "other", "ratifies"),
    op(&["autorisant", "la", "ratification"], "other", "ratifies"),
    op(&["ratifiant"], "other", "ratifies"),
    op(&["portant", "adhesion"], "other", "ratifies"),
    op(&["autorisant", "l", "adhesion"], "other", "ratifies"),
    op(&["portant", "approbation"], "other", "ratifies"),
    op(&["autorisant", "l", "approbation"], "other", "ratifies"),
    op(&["approuvant"], "other", "ratifies"),
    op(&["autorisant", "la", "signature"], "other", "ratifies"),
    // Interpretation.
    op(&["interpretant"], "other", "interprets"),
    op(&["portant", "interpretation"], "other", "interprets"),
    // Creation, institution and organisation. The platform has no `creates`
    // Relation Type: an act that creates something and names another act cites it.
    op(&["portant", "creation"], "creates", "cites"),
    op(&["creant"], "creates", "cites"),
    op(&["portant", "institution"], "creates", "cites"),
    op(&["instituant"], "creates", "cites"),
    op(&["portant", "organisation"], "other", "implements"),
    op(&["organisant"], "other", "implements"),
    op(&["portant", "reorganisation"], "amends", "implements"),
    op(&["reorganisant"], "amends", "implements"),
    // Derogation and suspension.
    op(&["portant", "suspension"], "suspends", "amends"),
    op(&["suspendant"], "suspends", "amends"),
    op(&["portant", "derogation"], "other", "amends"),
    op(&["derogeant"], "other", "amends"),
];
