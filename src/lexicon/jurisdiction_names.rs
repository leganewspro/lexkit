//! How titles write the name of a Jurisdiction, besides the names of the
//! platform's `jurisdictions` table (`jurisdictions.rs`).

/// How a Jurisdiction's name can open a judicial title (folded). A title that
/// opens with one of these, then `:` or a dash, names its Jurisdiction, even
/// one the platform does not hold (« Cour d'appel : … » with no city).
pub const JURISDICTION_OPENINGS: &[&str] = &[
    "cour commune de justice et d'arbitrage",
    "ccja",
    "lccja",
    "cour constitutionnelle",
    "cour de cassation",
    "conseil d'etat",
    "conseil d' etat",
    "cour supreme de justice",
    "la cour supreme",
    "csj",
    "haute cour militaire",
    "cour militaire",
    "cour d'appel",
    "cour des comptes",
    "le tribunal",
    "tribunal",
];

/// Other ways titles write a Jurisdiction the platform holds: folded words and
/// the Jurisdiction's key. Unlike an abbreviation of the table, an alias also
/// counts in lower case.
pub const JURISDICTION_ALIASES: &[(&[&str], &str)] = &[
    (&["ccja"], "cour-commune-de-justice-et-d-arbitrage"),
    (&["lccja"], "cour-commune-de-justice-et-d-arbitrage"),
    (&["csj"], "cour-supreme-de-justice"),
    (&["cour", "supreme"], "cour-supreme-de-justice"),
];
