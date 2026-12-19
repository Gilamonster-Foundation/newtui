//! The interactive components shipped by this crate.
//!
//! [`settings_panel`] is the pilot extraction: a host supplies its vocabulary,
//! drives the keys, draws the resulting view, and carries out the returned
//! intent. The component owns none of those effects.

pub mod accordion;
pub mod compound_picker;
pub mod dialer;
pub mod doc_tabs;
pub mod fold_list;
pub mod linked_panes;
pub mod picker;
pub mod settings_panel;
