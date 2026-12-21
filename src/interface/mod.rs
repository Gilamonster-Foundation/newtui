//! A host assembles an interface from typed components and named sources.
//!
//! [`Definition`] is data. [`Bindings`] describes the data the host can supply.
//! Only a [`Bound`] layout has passed validation. Keep editor buffers, content,
//! callbacks and runtime offsets in the host or the individual instances.
//!
//! ```
//! use newtui::interface::{Bindings, Definition, Node, Policy, Slot, Source};
//! let sources = Bindings::from([("jobs", Source::Entries), ("query", Source::Editor)]);
//! let frame = Node::frame("results", [
//!     Node::accordion("list", "jobs", Policy::default()).at(Slot::Body),
//!     Node::input("filter", "query", 1).at(Slot::Footer),
//! ]);
//! let layout = Definition::new(frame).bind(&sources)?;
//! let target = layout.node("list").unwrap().address().occurrence("42");
//! assert_eq!(target.node, "list");
//! # Ok::<(), newtui::interface::Invalid>(())
//! ```
mod binding;
mod definition;
pub mod dialog;
#[cfg(feature = "layout-documents")]
pub mod documents;
pub mod runtime;
pub mod scrollbar;

pub use binding::{Bindings, Bound, Invalid, Source};
pub use definition::{Address, Control, Definition, Node, Pin, Policy, Role, Slot};
