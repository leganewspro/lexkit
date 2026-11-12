//! Function words: subject introducers, determiners, and the words that end or extend the name of an act.

/// Words that open a subject clause. The introducer is excluded from the span.
///
/// The parser tries an operator before an introducer: « modifiant la loi n° … »
/// names a related act, and only « modifiant certaines dispositions… » with no
/// act after it opens a subject here.
pub const INTRODUCERS: &[&str] = &[
    // Attribution, organisation and regulation.
    "portant",
    "fixant",
    "instituant",
    "creant",
    "organisant",
    "reglementant",
    "reorganisant",
    "etablissant",
    "instaurant",
    "definissant",
    "encadrant",
    "reglant",
    "harmonisant",
    "unifiant",
    // Purpose.
    "visant",
    "tendant",
    "destine",
    "destinee",
    "destines",
    "destinees",
    // Modification, restructuring and extinction.
    "modifiant",
    "completant",
    "rectifiant",
    "revisant",
    "reformant",
    "abrogeant",
    "supprimant",
    "rapportant",
    "annulant",
    "prorogeant",
    "remplacant",
    "substituant",
    "renouvelant",
    "reconduisant",
    "etendant",
    "fusionnant",
    // Authorisation, grant and appointment.
    "approuvant",
    "autorisant",
    "accordant",
    "nommant",
    "conferant",
    "designant",
    "agreant",
    "octroyant",
    "attribuant",
    "habilitant",
    "allouant",
    "promulguant",
    // Regulation, injunction and derogation.
    "interdisant",
    "suspendant",
    "declarant",
    "prescrivant",
    "precisant",
    "ordonnant",
    "mettant",
    "reconnaissant",
    "determinant",
    "derogeant",
    "sanctionnant",
    "reprimant",
    "soumettant",
    "dispensant",
    "exonerant",
    "validant",
    // Supranational law.
    "transposant",
    "ratifiant",
    "interpretant",
    // Relational adjectives and past participles.
    "relatif",
    "relative",
    "relatifs",
    "relatives",
    "concernant",
    "applicable",
    "applicables",
    "pris",
    "prise",
    "prises",
    // Prepositions.
    "sur",
    "pour",
];

/// Articles that may precede a cited act after an operator.
pub const DETERMINERS: &[&str] = &[
    // Definite articles.
    "le", "la", "les", "l", // Contracted and prepositional articles.
    "au", "aux", "de", "du", "des", "d", // Indefinite articles.
    "un", "une", // Demonstratives.
    "ce", "cet", "cette", "ces", // Possessives.
    "son", "sa", "ses", "leur", "leurs",
];

/// Words that end the name of an act before its date: the name is over.
///
/// Words that recall an act already named (« précitée », « susvisée », « dite »)
/// are not listed: in « la loi précitée du 25 juin 2011 » the date still dates the act.
pub const NAME_STOPS: &[&str] = &[
    // Comparatives (« telle que modifiée »).
    "tel",
    "telle",
    "tels",
    "telles",
    // Adverbs of restriction, precision and addition.
    "ainsi",
    "notamment",
    "specialement",
    "principalement",
    "ensemble",
    "conjointement",
    "respectivement",
];

/// Words that describe a convention or a treaty inside its name (« Convention
/// sur les privilèges… », « Traité relatif à l'OHADA… »). They introduce a
/// subject elsewhere, but here the date still follows the name.
pub const NAME_DESCRIBERS: &[&str] = &[
    // Relational adjectives and participles.
    "relatif",
    "relative",
    "relatifs",
    "relatives",
    "concernant",
    "portant",
    "visant",
    "tendant",
    "instituant",
    "creant",
    "etablissant",
    "organisant",
    "regissant",
    // Prepositions of subject matter.
    "sur",
    "pour",
    "en",
    "dans",
    "avec",
    "entre",
    "contre",
];

/// Participles that introduce how an instrument was made, before its date
/// (« adoptée du 18 avril 1961 », « signé à Port-Louis le 17 octobre 1993 »).
///
/// « ratifiée » and « approuvée » are not listed: the date after them is the
/// date of the ratification or the approval, not of the instrument.
pub const MAKING: &[&str] = &[
    // Adoption, signature and conclusion.
    "adopte",
    "adoptee",
    "adoptes",
    "adoptees",
    "signe",
    "signee",
    "signes",
    "signees",
    "conclu",
    "conclue",
    "conclus",
    "conclues",
    "fait",
    "faite",
    "faits",
    "faites",
    "ouvert",
    "ouverte",
    "ouverts",
    "ouvertes",
    // Enactment, promulgation and deliberation.
    "edicte",
    "edictee",
    "edictes",
    "edictees",
    "promulgue",
    "promulguee",
    "promulgues",
    "promulguees",
    "delibere",
    "deliberee",
    "deliberes",
    "deliberees",
    // Taking and delivery.
    "pris",
    "prise",
    "prises",
    "rendu",
    "rendue",
    "rendus",
    "rendues",
];

/// Work Types whose word is also a common noun in a subject (« portant approbation
/// du formulaire unique », « institution de la déclaration et du paiement »).
/// After an operator, such a word names an act only with a number or a date.
pub const COMMON_NOUN_TYPES: &[&str] = &["declaration", "form"];
