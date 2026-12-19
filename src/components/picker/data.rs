//! Definitions shared by standalone and embedded pickers.

use std::{collections::BTreeSet, fmt, sync::Arc};

/// The field definition. The host resolves `source` to a catalog before use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerSpec {
    /// Host-owned field ID, independent of the catalog.
    pub id: String,
    /// Compact field caption.
    pub label: String,
    /// Catalog reference in the host's vocabulary.
    pub source: String,
    /// Maximum number of choices in the window (at least one).
    pub viewport: usize,
    /// Maximum query length in characters. None disables search.
    pub search: Option<usize>,
}

impl PickerSpec {
    /// Show up to six choices and allow a 64-character search.
    pub fn new(id: impl Into<String>, label: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            source: source.into(),
            viewport: 6,
            search: Some(64),
        }
    }
}

/// An entry in display order. Only its ID participates in selection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickerChoice {
    /// Opaque ID unique in this catalog.
    pub id: String,
    /// Display name, which need not be unique.
    pub label: String,
    /// Heading shared by consecutive entries.
    pub group: Option<String>,
    /// Additional searchable names.
    pub terms: Vec<String>,
    /// Short annotation beside the name.
    pub badge: Option<String>,
    /// Reason this choice can be inspected but cannot be selected.
    pub disabled: Option<String>,
}

impl PickerChoice {
    /// An enabled choice without annotations.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    pub(super) fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || std::iter::once(&self.label)
                .chain(&self.terms)
                .any(|term| term.to_lowercase().contains(query))
    }
}

/// A repeated ID would make selection ambiguous.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateChoiceId(pub String);

impl fmt::Display for DuplicateChoiceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "duplicate choice ID {:?}", self.0)
    }
}

impl std::error::Error for DuplicateChoiceId {}

/// Validated, ordered choices. Cloning a catalog shares the immutable entries.
#[derive(Clone, Debug, Default)]
pub struct PickerCatalog(Arc<[PickerChoice]>);

impl PickerCatalog {
    /// Preserve the supplied order and check identity before interaction.
    ///
    /// # Errors
    /// Returns the first duplicate ID.
    pub fn new(choices: impl IntoIterator<Item = PickerChoice>) -> Result<Self, DuplicateChoiceId> {
        let choices: Arc<[_]> = choices.into_iter().collect();
        let mut ids = BTreeSet::new();
        for choice in choices.iter() {
            if !ids.insert(&choice.id) {
                return Err(DuplicateChoiceId(choice.id.clone()));
            }
        }
        Ok(Self(choices))
    }

    /// All entries, including disabled ones.
    #[must_use]
    pub fn choices(&self) -> &[PickerChoice] {
        &self.0
    }

    pub(super) fn get(&self, id: &str) -> Option<&PickerChoice> {
        self.0.iter().find(|c| c.id == id)
    }
}

/// A bounded slice of the filtered catalog. Headings take no cursor positions.
#[derive(Debug)]
pub struct PickerWindow<'a> {
    /// Number of matches before the window.
    pub top: usize,
    /// Total matching choices, including disabled choices.
    pub total: usize,
    /// Choices in display order.
    pub choices: Vec<&'a PickerChoice>,
    /// Candidate position relative to the window.
    pub cursor: Option<usize>,
}

/// Standalone actions currently available. Hosts can reserve the final actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerAction {
    /// Move to the previous enabled match.
    Up,
    /// Move to the next enabled match.
    Down,
    /// Append a printable character.
    Filter,
    /// Erase one character.
    Backspace,
    /// Inspect the preceding part of a label.
    Left,
    /// Inspect the following part of a label.
    Right,
    /// Restore the menu.
    Open,
    /// Retain the current draft and close the menu.
    Collapse,
    /// Commit the valid candidate.
    Accept,
    /// Discard the draft.
    Cancel,
}

/// The single intent returned by standalone use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerResult {
    /// The host may apply this choice ID.
    Accepted(String),
    /// No choice should be applied.
    Cancelled,
}
