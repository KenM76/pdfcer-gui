//! Which pages a verb acts on: the rail's page selection and the page-range
//! syntax every range field shares ([`pageselection`]), and the radio group the
//! page-set windows draw ([`page_scope`]).

#![forbid(unsafe_code)]

pub mod page_scope;
pub mod pageselection;
/// The radio group's wording.
pub mod text;
