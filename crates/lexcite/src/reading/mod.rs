//! Readers: each recognises one piece of a legal text at a position and
//! says where it ends.
//!
//! They know French legal writing (a date, a reference number, the document type of an
//! act, its identification zone, an operator and the acts after it, the name
//! of an instrument, the pieces of a judicial title) and nothing about what
//! the piece means to the text around it. The title parser and the citation
//! finder are built from them.

pub mod date;
pub mod document_type;
pub mod judicial;
pub mod jurisdiction;
pub mod name;
pub mod operator;
pub mod reference;
pub mod zone;
