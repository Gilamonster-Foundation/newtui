//! Searchable selection by stable ID.
//!
//! Use [`crate::Component::handle`] on its own. In a form, send only editing keys to
//! [`Picker::browse`] and let the parent own traversal and the final result.

mod data;
mod presentation;
mod render;

pub use data::{
    DuplicateChoiceId, PickerAction, PickerCatalog, PickerChoice, PickerResult, PickerSpec,
    PickerWindow,
};
pub use render::{picker_row, PickerField};

use crate::Key;

/// An independent draft and search over a resolved catalog.
#[derive(Clone, Debug)]
pub struct Picker {
    spec: PickerSpec,
    catalog: PickerCatalog,
    current: Option<String>,
    // Retain the previous draft while a query has no enabled results.
    draft: Option<String>,
    query: String,
    matches: Vec<usize>,
    top: usize,
    expanded: bool,
    offset: usize,
    problem: Option<String>,
    result: Option<PickerResult>,
}

impl Picker {
    /// Open on the supplied draft, otherwise on the current choice. An
    /// unresolved value requires explicit navigation before it can be accepted.
    #[must_use]
    pub fn new(
        spec: PickerSpec,
        catalog: PickerCatalog,
        current: Option<String>,
        draft: Option<String>,
    ) -> Self {
        let mut picker = Self {
            spec,
            catalog,
            draft: draft.or_else(|| current.clone()),
            current,
            query: String::new(),
            matches: Vec::new(),
            top: 0,
            expanded: true,
            offset: 0,
            problem: None,
            result: None,
        };
        picker.reconcile();
        picker
    }

    /// The original field definition.
    #[must_use]
    pub fn spec(&self) -> &PickerSpec {
        &self.spec
    }

    /// The ID in effect before editing, even when absent from the catalog.
    #[must_use]
    pub fn current_id(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// The item under the cursor, including its full label for inspection.
    #[must_use]
    pub fn candidate(&self) -> Option<&PickerChoice> {
        self.cursor().map(|i| self.choice(i))
    }

    /// ID to preview or include in a parent draft.
    #[must_use]
    pub fn candidate_id(&self) -> Option<&str> {
        self.candidate().map(|c| c.id.as_str())
    }

    /// Whether there is an enabled, matching candidate.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.candidate().is_some()
    }

    /// Search text retained across focus changes.
    #[must_use]
    pub fn filter(&self) -> &str {
        &self.query
    }

    /// Whether this menu is open.
    #[must_use]
    pub fn expanded(&self) -> bool {
        self.expanded
    }

    /// Standalone intent after a terminal transition.
    #[must_use]
    pub fn result(&self) -> Option<&PickerResult> {
        self.result.as_ref()
    }

    /// Why there is no candidate, if selection is blocked.
    #[must_use]
    pub fn message(&self) -> Option<String> {
        if self.matches.is_empty() {
            let empty = if self.catalog.choices().is_empty() {
                "No choices"
            } else {
                "No matches"
            };
            return Some(match &self.problem {
                Some(reason) => format!("{empty}. {reason}"),
                None => empty.into(),
            });
        }
        if self.problem.is_some() {
            return self.problem.clone();
        }
        if !self.valid() {
            return Some(if self.neighbor(true).is_some() {
                "Use ↑↓ to select".into()
            } else {
                "No enabled matches".into()
            });
        }
        None
    }

    /// The retained window, available even when collapsed.
    #[must_use]
    pub fn window(&self) -> PickerWindow<'_> {
        let choices = self
            .matches
            .iter()
            .skip(self.top)
            .take(self.limit())
            .map(|&i| &self.catalog.choices()[i])
            .collect();
        PickerWindow {
            top: self.top,
            total: self.matches.len(),
            choices,
            cursor: self.cursor().map(|i| i - self.top),
        }
    }

    /// Restore this field on focus without resetting its filter or cursor.
    pub fn open(&mut self) {
        if self.result.is_none() {
            self.expanded = true;
        }
    }

    /// Leave this field without committing it.
    pub fn collapse(&mut self) {
        self.expanded = false;
    }

    /// Discard edits on parent cancellation. No standalone intent is emitted.
    pub fn discard(&mut self) {
        if self.result.is_some() {
            return;
        }
        self.collapse();
        self.draft.clone_from(&self.current);
        self.query.clear();
        self.problem = None;
        self.top = 0;
        self.reconcile();
    }

    /// Replace the resolved choices. A missing or disabled draft stays
    /// unresolved until an explicit arrow, even if the same ID returns.
    ///
    /// A disabled reason from an earlier catalog must also disappear when
    /// the host restores the choice, as in the dependent fields in #57.
    ///
    /// ```
    /// use newtui::components::picker::{Picker, PickerCatalog, PickerChoice, PickerSpec};
    /// let zone = PickerChoice::new("a", "Zone A");
    /// let mut blocked = zone.clone();
    /// blocked.disabled = Some("closed".into());
    /// let mut field = Picker::new(PickerSpec::new("zone", "Zone", "zones"),
    ///     PickerCatalog::new([blocked]).unwrap(), Some("a".into()), None);
    /// assert!(field.message().unwrap().contains("closed"));
    /// field.refresh(PickerCatalog::new([zone]).unwrap());
    /// assert!(!field.message().unwrap().contains("closed"));
    /// assert!(!field.valid());
    /// ```
    pub fn refresh(&mut self, catalog: PickerCatalog) {
        if self.result.is_some() {
            return;
        }
        self.catalog = catalog;
        // An invalidated draft stays empty. A reason from the previous
        // catalog can no longer describe the choices now on screen.
        self.problem = None;
        self.reconcile();
    }

    fn reconcile(&mut self) {
        self.refilter();
        if let Some(id) = &self.draft {
            self.problem = match self.catalog.get(id) {
                None => Some(format!("{id} unavailable. Choose again")),
                Some(choice) if choice.disabled.is_some() => Some(format!(
                    "{} disabled: {}. Choose again",
                    choice.label,
                    choice.disabled.as_deref().unwrap_or_default()
                )),
                Some(_) if self.cursor().is_none() && !self.matches.is_empty() => {
                    Some(format!("{id} no longer matches. Choose again"))
                }
                Some(_) => None,
            };
            if self.problem.is_some() {
                self.draft = None;
            }
        }
        self.reveal();
    }

    fn limit(&self) -> usize {
        self.spec.viewport.max(1)
    }

    fn choice(&self, index: usize) -> &PickerChoice {
        &self.catalog.choices()[self.matches[index]]
    }

    fn cursor(&self) -> Option<usize> {
        let id = self.draft.as_deref()?;
        self.matches
            .iter()
            .position(|&i| self.catalog.choices()[i].id == id)
    }

    fn neighbor(&self, down: bool) -> Option<usize> {
        let enabled = |i: &usize| self.choice(*i).disabled.is_none();
        let cursor = self.cursor();
        if down {
            (cursor.map_or(0, |i| i + 1)..self.matches.len()).find(enabled)
        } else {
            (0..cursor.unwrap_or(self.matches.len()))
                .rev()
                .find(enabled)
        }
    }

    fn reveal(&mut self) {
        self.offset = 0;
        self.top = self
            .top
            .min(self.matches.len().saturating_sub(self.limit()));
        if let Some(i) = self.cursor() {
            self.top = self.top.clamp((i + 1).saturating_sub(self.limit()), i);
        }
    }

    fn refilter(&mut self) {
        let query = self.query.to_lowercase();
        self.matches = self
            .catalog
            .choices()
            .iter()
            .enumerate()
            .filter(|(_, c)| c.matches(&query))
            .map(|(i, _)| i)
            .collect();
    }

    fn edit(&mut self) {
        self.refilter();
        self.top = 0;
        if self.draft.is_some() && self.cursor().is_none() {
            if let Some(i) = self.neighbor(true) {
                self.draft = Some(self.choice(i).id.clone());
            }
        }
        self.reveal();
    }

    fn can_type(&self) -> bool {
        self.spec
            .search
            .is_some_and(|max| self.query.chars().count() < max)
    }

    fn can_pan(&self) -> bool {
        self.candidate()
            .is_some_and(|c| self.offset + 1 < c.label.chars().count())
    }

    /// Available standalone actions. Navigation also reopens a collapsed menu.
    #[must_use]
    pub fn actions(&self) -> Vec<PickerAction> {
        use PickerAction::{
            Accept, Backspace, Cancel, Collapse, Down, Filter, Left, Open, Right, Up,
        };
        if self.result.is_some() {
            return Vec::new();
        }
        let mut actions = if self.expanded {
            vec![Collapse]
        } else {
            vec![Open, Cancel]
        };
        for (action, available) in [
            (Up, self.neighbor(false).is_some()),
            (Down, self.neighbor(true).is_some()),
            (Filter, self.can_type()),
            (Backspace, !self.query.is_empty()),
            (Left, self.offset > 0),
            (Right, self.can_pan()),
            (Accept, self.valid()),
        ] {
            if available {
                actions.push(action);
            }
        }
        actions
    }

    /// Handle editing only. Returns false for host keys including Tab,
    /// Shift+Tab, Enter and Esc. This method can never produce a result.
    pub fn browse(&mut self, key: Key) -> bool {
        if self.result.is_some() {
            return false;
        }
        match key {
            Key::Up | Key::Down => {
                if let Some(i) = self.neighbor(key == Key::Down) {
                    self.draft = Some(self.choice(i).id.clone());
                    self.problem = None;
                    self.reveal();
                }
            }
            Key::Char(c) if self.can_type() && !c.is_control() => {
                self.query.push(c);
                self.edit();
            }
            Key::Backspace if !self.query.is_empty() => {
                self.query.pop();
                self.edit();
            }
            Key::Left if self.offset > 0 => self.offset -= 1,
            Key::Right if self.can_pan() => self.offset += 1,
            _ => return false,
        }
        self.open();
        true
    }
}
