//! A short ordered choice edited in place.
//!
//! Standalone callers use [`Component::handle`]. A parent routes edits through
//! [`Dialer::step`] and owns all traversal, validation and final decisions.
//! The catalog is shared with Picker. Headings and search metadata do not
//! affect dial positions.

mod render;

use crate::{Component, Fingerprint, Flow, Key, Row, View};

pub use super::picker::{
    DuplicateChoiceId, PickerCatalog as DialerCatalog, PickerChoice as DialerStop,
    PickerResult as DialerResult,
};

/// Immutable field definition. The host resolves the source to an ordered catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialerSpec {
    /// Field identity, independent of the catalog.
    pub id: String,
    /// Display caption.
    pub label: String,
    /// Catalog name in the host's vocabulary.
    pub source: String,
    /// Accept digits 1 through 9 as one-based stop positions.
    pub digits: bool,
    /// Use ASCII markers and substitute non-ASCII label characters with '?'.
    pub ascii: bool,
}

impl DialerSpec {
    /// A Unicode dial with no digit bindings.
    pub fn new(id: impl Into<String>, label: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            source: source.into(),
            digits: false,
            ascii: false,
        }
    }
}

/// A field's private draft over immutable, shareable stops.
#[derive(Clone, Debug)]
pub struct Dialer {
    spec: DialerSpec,
    catalog: DialerCatalog,
    current: Option<String>,
    // Only meaningful within this catalog. Refresh resolves by ID before replacing it.
    index: Option<usize>,
    problem: Option<String>,
    focused: bool,
    result: Option<DialerResult>,
}

impl Dialer {
    /// Start focused, on the explicit draft or otherwise the current ID.
    /// An unknown or disabled ID leaves the dial unresolved until a deliberate edit.
    #[must_use]
    pub fn new(
        spec: DialerSpec,
        catalog: DialerCatalog,
        current: Option<String>,
        draft: Option<String>,
    ) -> Self {
        let mut dial = Self {
            spec,
            catalog,
            current,
            index: None,
            problem: None,
            focused: true,
            result: None,
        };
        dial.resolve(draft.or_else(|| dial.current.clone()));
        dial
    }

    /// The supplied definition.
    #[must_use]
    pub fn spec(&self) -> &DialerSpec {
        &self.spec
    }

    /// Every stop in display order, including disabled positions and reasons.
    #[must_use]
    pub fn stops(&self) -> &[DialerStop] {
        self.catalog.choices()
    }

    /// The original value. Editing and accepting never change this snapshot.
    #[must_use]
    pub fn current_id(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// The enabled draft stop, if resolved.
    #[must_use]
    pub fn candidate(&self) -> Option<&DialerStop> {
        self.index.map(|i| &self.stops()[i])
    }

    /// The draft ID for a live preview or a composed result.
    #[must_use]
    pub fn candidate_id(&self) -> Option<&str> {
        self.candidate().map(|c| c.id.as_str())
    }

    /// One-based displayed position, including disabled gaps.
    #[must_use]
    pub fn position(&self) -> Option<usize> {
        self.index.map(|i| i + 1)
    }

    /// Whether the draft identifies an enabled stop.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.index.is_some()
    }

    /// True for an empty catalog or one with no enabled stops.
    #[must_use]
    pub fn disabled(&self) -> bool {
        self.stops().iter().all(|c| c.disabled.is_some())
    }

    /// Explanation for an unresolved choice.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        if self.valid() {
            return None;
        }
        if let Some(problem) = self.problem.as_deref() {
            return Some(problem);
        }
        Some(if self.stops().is_empty() {
            "No choices"
        } else if self.disabled() {
            "No enabled choices"
        } else {
            "Choose a value"
        })
    }

    /// Whether editing keys are routed to this dial.
    #[must_use]
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Focus never applies or clears a draft.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Whether a left step would select a different stop.
    #[must_use]
    pub fn can_left(&self) -> bool {
        self.neighbor(false).is_some()
    }

    /// Whether a right step would select a different stop.
    #[must_use]
    pub fn can_right(&self) -> bool {
        self.neighbor(true).is_some()
    }

    /// The single standalone decision. Parent-driven editing never sets it.
    #[must_use]
    pub fn result(&self) -> Option<&DialerResult> {
        self.result.as_ref()
    }

    /// Restore the current ID without emitting a standalone decision.
    pub fn discard(&mut self) {
        if self.result.is_none() {
            self.resolve(self.current.clone());
        }
    }

    /// Resolve the draft by ID against the new catalog. A lost choice requires
    /// fresh input even if a later refresh brings that ID back.
    pub fn refresh(&mut self, catalog: DialerCatalog) {
        if self.result.is_some() {
            return;
        }
        let draft = self.candidate_id().map(str::to_owned);
        self.catalog = catalog;
        self.resolve(draft);
    }

    fn resolve(&mut self, id: Option<String>) {
        self.index = None;
        self.problem = None;
        let Some(id) = id else {
            return;
        };
        let Some(i) = self.stops().iter().position(|c| c.id == id) else {
            self.problem = Some(format!("{id} unavailable"));
            return;
        };
        let stop = &self.stops()[i];
        if let Some(reason) = &stop.disabled {
            self.problem = Some(format!("{} disabled: {reason}", stop.label));
        } else {
            self.index = Some(i);
        }
    }

    fn neighbor(&self, right: bool) -> Option<usize> {
        if !self.focused || self.result.is_some() {
            return None;
        }
        let enabled = |i: &usize| self.stops()[*i].disabled.is_none();
        let end = self.stops().len();
        if right {
            (self.index.map_or(0, |i| i + 1)..end).find(enabled)
        } else {
            (0..self.index.unwrap_or(end)).rev().find(enabled)
        }
    }

    /// Edit without submitting. Right starts an unresolved draft at the first
    /// enabled stop, Left at the last. Arrows clamp. Unbound keys and invalid
    /// shortcuts return false so a parent can handle them.
    pub fn step(&mut self, key: Key) -> bool {
        if !self.focused || self.result.is_some() {
            return false;
        }
        let next = match key {
            Key::Left | Key::Right => self.neighbor(key == Key::Right),
            Key::Char(c @ '1'..='9') if self.spec.digits => {
                let i = c as usize - '1' as usize;
                if self
                    .stops()
                    .get(i)
                    .is_none_or(|stop| stop.disabled.is_some())
                {
                    return false;
                }
                Some(i)
            }
            _ => return false,
        };
        if let Some(i) = next {
            self.index = Some(i);
            self.problem = None;
        }
        true
    }
}

impl Component for Dialer {
    fn handle(&mut self, key: Key) -> Flow {
        if !self.focused || self.result.is_some() {
            return Flow::Stay;
        }
        match key {
            Key::Enter => {
                if let Some(id) = self.candidate_id() {
                    self.result = Some(DialerResult::Accepted(id.into()));
                    return Flow::Close(true);
                }
            }
            Key::Esc => {
                self.discard();
                self.result = Some(DialerResult::Cancelled);
                return Flow::Close(false);
            }
            _ => {
                self.step(key);
            }
        }
        Flow::Stay
    }

    fn view(&self) -> View {
        let mut row = Row::new(
            &self.spec.label,
            self.candidate().map_or("", |c| c.label.as_str()),
        )
        .note(self.message().unwrap_or_default());
        row.selected = self.focused;
        row.adjustable = self.can_left() || self.can_right();
        let hint = match &self.result {
            Some(DialerResult::Accepted(_)) => "Accepted",
            Some(DialerResult::Cancelled) => "Cancelled",
            None if !self.focused => "",
            None if self.disabled() => "Esc cancel",
            None if !self.valid() => "←→ choose · Esc cancel",
            None if !row.adjustable => "Enter apply · Esc cancel",
            None => "←→ change · Enter apply · Esc cancel",
        };
        let view = View::titled(&self.spec.label).row(row);
        if self.spec.ascii {
            view.footer(hint.replace("←→", "<>").replace('·', "|"))
        } else {
            view.footer(hint)
        }
    }

    fn fingerprint(&self) -> Fingerprint {
        let mut fp = Fingerprint::of_view(&self.view())
            .and(&self.spec.id)
            .and(&self.spec.source)
            .and(self.spec.digits)
            .and(self.spec.ascii)
            .and(self.focused)
            .and(self.position().unwrap_or(0))
            .and(self.current.is_some())
            .and(self.current_id().unwrap_or_default())
            .and(self.problem.is_some());
        for stop in self.stops() {
            fp = fp
                .and(&stop.id)
                .and(&stop.label)
                .and(stop.disabled.is_some())
                .and(stop.disabled.as_deref().unwrap_or_default());
        }
        fp
    }
}
