//! The host's declarative inputs and the single form result.
use super::{DialerSpec, PickerCatalog, PickerSpec};
use std::{collections::BTreeMap, fmt};

/// Named catalogs. Each catalog validates its own choice IDs and preserves order.
pub type Catalogs = BTreeMap<String, PickerCatalog>;
/// Leaf ID to choice ID. Only active, resolved leaves appear in a preview.
pub type Selections = BTreeMap<String, String>;

/// An ordered form or inline group.
#[derive(Clone, Debug)]
pub struct CompoundSpec {
    /// Unique across the whole tree, including the root.
    pub id: String,
    /// Caption in a summary or title.
    pub label: String,
    /// Children in display order.
    pub fields: Vec<FieldSpec>,
}

impl CompoundSpec {
    /// Describe a root or group, with no transient state.
    pub fn new(id: impl Into<String>, label: impl Into<String>, fields: Vec<FieldSpec>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            fields,
        }
    }
}

/// Embed an existing control definition unchanged.
#[derive(Clone, Debug)]
pub enum FieldKind {
    /// Searchable choices.
    Picker(PickerSpec),
    /// Ordered stops.
    Dialer(DialerSpec),
    /// An inline group with its own ordered fields.
    Group(CompoundSpec),
}

/// Match the selected ID of an active, resolved leaf.
#[derive(Clone, Debug)]
pub struct Condition {
    /// Referenced leaf.
    pub field: String,
    /// Required choice ID.
    pub equals: String,
}

/// Resolve a leaf's catalog from another active leaf's draft.
#[derive(Clone, Debug)]
pub struct SourceBy {
    /// Referenced leaf.
    pub field: String,
    /// Choice ID to catalog name. An unmatched case leaves the field unresolved.
    pub cases: BTreeMap<String, String>,
}

/// A field with optional dependencies. A group gates all descendants.
#[derive(Clone, Debug)]
pub struct FieldSpec {
    /// Definition shared with standalone use.
    pub kind: FieldKind,
    /// Hide and skip unless this condition holds.
    pub visible_when: Option<Condition>,
    /// Exclude from traversal and submission unless this condition holds.
    pub enabled_when: Option<Condition>,
    /// When present, replaces the leaf's fixed source entirely.
    pub source_by: Option<SourceBy>,
}

impl From<PickerSpec> for FieldSpec {
    fn from(spec: PickerSpec) -> Self {
        Self::new(FieldKind::Picker(spec))
    }
}
impl From<DialerSpec> for FieldSpec {
    fn from(spec: DialerSpec) -> Self {
        Self::new(FieldKind::Dialer(spec))
    }
}
impl From<CompoundSpec> for FieldSpec {
    fn from(spec: CompoundSpec) -> Self {
        Self::new(FieldKind::Group(spec))
    }
}

impl FieldSpec {
    /// An unconditional field.
    #[must_use]
    pub fn new(kind: FieldKind) -> Self {
        Self {
            kind,
            visible_when: None,
            enabled_when: None,
            source_by: None,
        }
    }

    /// Display only for this selection.
    #[must_use]
    pub fn visible_when(mut self, field: impl Into<String>, equals: impl Into<String>) -> Self {
        self.visible_when = Some(Condition {
            field: field.into(),
            equals: equals.into(),
        });
        self
    }

    /// Activate only for this selection.
    #[must_use]
    pub fn enabled_when(mut self, field: impl Into<String>, equals: impl Into<String>) -> Self {
        self.enabled_when = Some(Condition {
            field: field.into(),
            equals: equals.into(),
        });
        self
    }

    /// Choose from named catalogs using another leaf.
    #[must_use]
    pub fn source_by(mut self, field: impl Into<String>, cases: BTreeMap<String, String>) -> Self {
        self.source_by = Some(SourceBy {
            field: field.into(),
            cases,
        });
        self
    }

    /// Stable field ID.
    #[must_use]
    pub fn id(&self) -> &str {
        match &self.kind {
            FieldKind::Picker(p) => &p.id,
            FieldKind::Dialer(d) => &d.id,
            FieldKind::Group(g) => &g.id,
        }
    }

    pub(super) fn label(&self) -> &str {
        match &self.kind {
            FieldKind::Picker(p) => &p.label,
            FieldKind::Dialer(d) => &d.label,
            FieldKind::Group(g) => &g.label,
        }
    }

    pub(super) fn source(&self) -> Option<&str> {
        match &self.kind {
            FieldKind::Picker(p) => Some(&p.source),
            FieldKind::Dialer(d) => Some(&d.source),
            FieldKind::Group(_) => None,
        }
    }

    pub(super) fn conditions(&self) -> impl Iterator<Item = &Condition> {
        self.visible_when.iter().chain(&self.enabled_when)
    }
}

/// A malformed definition or unknown input, identified before changing state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecError {
    /// Offending ID.
    pub field: String,
    /// Explanation for the host.
    pub reason: String,
}

impl SpecError {
    pub(super) fn new(field: &str, reason: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            reason: reason.into(),
        }
    }
}
impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.reason)
    }
}
impl std::error::Error for SpecError {}

/// The one intent the root returns. The host owns all effects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompoundResult {
    /// A complete selection of active leaves.
    Accepted(Selections),
    /// No values submitted.
    Cancelled,
}
