//! Courts that open a judicial title.

use super::Court;

/// Courts. A court name opens the title and is followed by `:` or a dash.
pub const COURTS: &[Court] = &[
    Court {
        name: "cour commune de justice et d'arbitrage",
        jurisdiction: "OHADA",
    },
    Court {
        name: "ccja",
        jurisdiction: "OHADA",
    },
    Court {
        name: "lccja",
        jurisdiction: "OHADA",
    },
    Court {
        name: "cour constitutionnelle",
        jurisdiction: "CD",
    },
    Court {
        name: "cour de cassation",
        jurisdiction: "CD",
    },
    Court {
        name: "conseil d'etat",
        jurisdiction: "CD",
    },
    Court {
        name: "conseil d' etat",
        jurisdiction: "CD",
    },
    Court {
        name: "cour supreme de justice",
        jurisdiction: "CD",
    },
    Court {
        name: "la cour supreme",
        jurisdiction: "CD",
    },
    Court {
        name: "csj",
        jurisdiction: "CD",
    },
    Court {
        name: "haute cour militaire",
        jurisdiction: "CD",
    },
    Court {
        name: "cour militaire",
        jurisdiction: "CD",
    },
    Court {
        name: "cour d'appel",
        jurisdiction: "CD",
    },
    Court {
        name: "cour des comptes",
        jurisdiction: "CD",
    },
    Court {
        name: "le tribunal",
        jurisdiction: "CD",
    },
    Court {
        name: "tribunal",
        jurisdiction: "CD",
    },
];
