//! Ordered Picker, Dialer and group definitions with one root decision.
//! The host owns the catalogs, choice vocabulary and all effects.
mod input;
mod plan;
mod presentation;
mod spec;

use super::{
    dialer::{Dialer, DialerSpec},
    picker::{Picker, PickerCatalog, PickerSpec},
};
use plan::Plan;
use std::sync::Arc;

pub use input::CompoundAction;
pub use spec::{
    Catalogs, CompoundResult, CompoundSpec, Condition, FieldKind, FieldSpec, Selections, SourceBy,
    SpecError,
};

#[derive(Clone, Debug)]
enum Control {
    Picker(Picker),
    Dialer(Dialer),
    Group,
}

#[derive(Clone, Debug)]
struct State {
    control: Control,
    source: Option<String>,
    active: bool,
}

impl State {
    fn candidate(&self) -> Option<&str> {
        if !self.active {
            return None;
        }
        match &self.control {
            Control::Picker(p) => p.candidate_id(),
            Control::Dialer(d) => d.candidate_id(),
            Control::Group => None,
        }
    }

    fn focus(&mut self, focused: bool) {
        match &mut self.control {
            Control::Picker(p) if focused => p.open(),
            Control::Picker(p) => p.collapse(),
            Control::Dialer(d) => d.set_focused(focused),
            Control::Group => {}
        }
    }
}

/// Independent editing state over a validated field tree.
#[derive(Clone, Debug)]
pub struct CompoundPicker {
    plan: Arc<Plan>,
    catalogs: Catalogs,
    initial: Selections,
    states: Vec<State>,
    focus: Option<usize>,
    result: Option<CompoundResult>,
}

impl CompoundPicker {
    /// Validate the tree before opening the first active field. A missing or
    /// unavailable initial choice requires an explicit edit.
    ///
    /// # Errors
    /// Returns the offending field for duplicate IDs, unknown references or cycles.
    pub fn new(
        spec: CompoundSpec,
        catalogs: Catalogs,
        initial: Selections,
    ) -> Result<Self, SpecError> {
        let plan = Arc::new(Plan::compile(spec, &catalogs, &initial)?);
        let mut form = Self {
            plan,
            catalogs,
            initial,
            states: vec![],
            focus: None,
            result: None,
        };
        form.reset();
        Ok(form)
    }

    fn reset(&mut self) {
        self.focus = None;
        self.states = vec![
            State {
                control: Control::Group,
                source: None,
                active: false
            };
            self.plan.nodes.len()
        ];
        self.reconcile(None);
    }

    /// Initial IDs, including unresolved and inactive values.
    #[must_use]
    pub fn initial(&self) -> &Selections {
        &self.initial
    }

    /// A preview in host IDs. Inactive and unresolved fields supply no value.
    #[must_use]
    pub fn draft(&self) -> Selections {
        self.plan
            .nodes
            .iter()
            .zip(&self.states)
            .filter_map(|(node, state)| {
                Some((node.field.id().to_owned(), state.candidate()?.to_owned()))
            })
            .collect()
    }

    /// The active selection of a leaf, if resolved.
    #[must_use]
    pub fn candidate_id(&self, id: &str) -> Option<&str> {
        self.states[*self.plan.index.get(id)?].candidate()
    }

    /// Whether this field participates in the current form.
    #[must_use]
    pub fn active(&self, id: &str) -> bool {
        self.plan
            .index
            .get(id)
            .is_some_and(|&i| self.states[i].active)
    }

    /// Read a menu's retained query, cursor and viewport, even off focus.
    #[must_use]
    pub fn picker(&self, id: &str) -> Option<&Picker> {
        match &self.states[*self.plan.index.get(id)?].control {
            Control::Picker(p) => Some(p),
            _ => None,
        }
    }

    /// Read a dial's retained state without giving it ownership of submission.
    #[must_use]
    pub fn dialer(&self, id: &str) -> Option<&Dialer> {
        match &self.states[*self.plan.index.get(id)?].control {
            Control::Dialer(d) => Some(d),
            _ => None,
        }
    }

    /// Root, open groups and focused field, in that order. Empty without focus.
    #[must_use]
    pub fn active_path(&self) -> Vec<&str> {
        let mut path = Vec::new();
        let mut next = self.focus;
        while let Some(i) = next {
            path.push(self.plan.nodes[i].field.id());
            next = self.plan.nodes[i].parent;
        }
        if !path.is_empty() {
            path.push(&self.plan.root);
        }
        path.reverse();
        path
    }

    /// The single terminal intent, set alongside the closing flow.
    #[must_use]
    pub fn result(&self) -> Option<&CompoundResult> {
        self.result.as_ref()
    }

    /// Replace a named catalog for every field using it. Preserve valid IDs
    /// across reorderings. A lost choice requires fresh input.
    ///
    /// # Errors
    /// An unknown name is rejected without changing any drafts.
    pub fn refresh(&mut self, name: &str, catalog: PickerCatalog) -> Result<(), SpecError> {
        let slot = self
            .catalogs
            .get_mut(name)
            .ok_or_else(|| SpecError::new(name, "unknown catalog"))?;
        if self.result.is_none() {
            *slot = catalog;
            self.reconcile(Some(name));
        }
        Ok(())
    }

    fn reconcile(&mut self, changed: Option<&str>) {
        for &i in &self.plan.order {
            let node = &self.plan.nodes[i];
            let f = &node.field;
            let active = node.parent.is_none_or(|j| self.states[j].active)
                && f.conditions()
                    .all(|c| self.candidate_id(&c.field) == Some(c.equals.as_str()));
            self.states[i].active = active;
            let Some(fixed) = f.source() else { continue };
            let source = match &f.source_by {
                None => Some(fixed),
                Some(by) => self
                    .candidate_id(&by.field)
                    .and_then(|key| by.cases.get(key))
                    .map(String::as_str),
            };
            let state = &mut self.states[i];
            let new = matches!(state.control, Control::Group);
            let refreshed = changed.is_some() && changed == source;
            if !new && source == state.source.as_deref() && !refreshed {
                continue;
            }
            let catalog = source.map(|s| self.catalogs[s].clone()).unwrap_or_default();
            state.source = source.map(str::to_owned);
            match &mut state.control {
                Control::Picker(p) => p.refresh(catalog),
                Control::Dialer(d) => d.refresh(catalog),
                Control::Group => {
                    let initial = self.initial.get(f.id()).cloned();
                    state.control = match &f.kind {
                        FieldKind::Picker(p) => {
                            Control::Picker(Picker::new(p.clone(), catalog, initial, None))
                        }
                        FieldKind::Dialer(d) => {
                            Control::Dialer(Dialer::new(d.clone(), catalog, initial, None))
                        }
                        FieldKind::Group(_) => unreachable!("groups have no source"),
                    };
                    state.focus(false);
                }
            }
        }
        // An empty group has nowhere to enter. Group activity has already gated
        // the leaves, so a reverse pass can propagate their availability up.
        for state in &mut self.states {
            if matches!(state.control, Control::Group) {
                state.active = false;
            }
        }
        for (i, node) in self.plan.nodes.iter().enumerate().rev() {
            if let Some(parent) = node.parent {
                self.states[parent].active |= self.states[i].active;
            }
        }
        if self.focus.is_none_or(|i| !self.states[i].active) {
            self.move_to(self.next(false));
        }
    }

    fn invalid(&self) -> Option<usize> {
        self.plan.order.iter().copied().find(|&i| {
            let s = &self.states[i];
            s.active && !matches!(s.control, Control::Group) && s.candidate().is_none()
        })
    }

    /// Every active leaf is required, and at least one must be active.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.states.iter().any(|s| s.active) && self.invalid().is_none()
    }

    /// First error in dependency order, including the offending field ID.
    #[must_use]
    pub fn problem(&self) -> Option<SpecError> {
        if !self.states.iter().any(|s| s.active) {
            return Some(SpecError::new(&self.plan.root, "No active fields"));
        }
        let i = self.invalid()?;
        let reason = match &self.states[i].control {
            _ if self.states[i].source.is_none() => Some("No matching catalog".into()),
            Control::Picker(p) => p.message(),
            Control::Dialer(d) => d.message().map(str::to_owned),
            Control::Group => None,
        };
        Some(SpecError::new(
            self.plan.nodes[i].field.id(),
            reason.unwrap_or_default(),
        ))
    }
}
