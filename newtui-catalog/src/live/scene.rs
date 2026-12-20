//! Fixture data and host shortcuts. The shared runtime owns focus,
//! assignments, expansion, live following and each list's reading window.
mod editing;
mod measure;
mod pointer;

use super::{
    definition::Definition,
    story::{self, Entry, Kind, RESULTS, STEPS},
};
use newtui::{
    components::accordion::{Accordion, Action},
    editor::{Edit, Editor},
    interface::{
        runtime::{Effect, Intent, Runtime},
        Address, Slot,
    },
    Key,
};
use std::collections::BTreeMap;

pub(super) use measure::{FrameSize, Part};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Input,
    History,
    Plan,
}

pub struct Scene {
    pub def: Definition,
    pub tick: usize,
    pub editor: Editor,
    pub notice: Option<String>,
    pub ui: Runtime,
    pub entries: Vec<Entry>,
    pub dismissed: bool,
    anchors: BTreeMap<String, usize>,
    pub show_top: bool,
    pub size: (usize, usize),
    prompts: Vec<String>,
    started: Option<usize>,
    #[cfg(test)]
    pub trace: Vec<Intent>,
}

impl Scene {
    pub fn new(def: Definition) -> Self {
        let ui = Runtime::new(def.bound().clone(), def.id(Slot::Footer));
        let editor = if def.hosts() {
            Editor::single_line(Edit::Emacs)
        } else {
            Editor::new(Edit::Emacs)
        };
        let mut scene = Self {
            def,
            tick: 0,
            editor,
            notice: None,
            ui,
            entries: vec![],
            dismissed: false,
            anchors: BTreeMap::new(),
            show_top: false,
            size: (80, 24),
            prompts: vec![],
            started: None,
            #[cfg(test)]
            trace: vec![],
        };
        scene.refresh();
        scene
    }

    #[cfg(test)]
    pub(super) fn source_anchor(&self, id: &str) -> usize {
        self.anchors.get(id).copied().unwrap_or(usize::MAX)
    }

    pub fn ready(&self) -> bool {
        self.def.hosts() || self.tick >= story::READY
    }

    pub fn progress(&self) -> usize {
        story::progress(self.started.map(|start| self.tick - start))
    }

    pub fn has_plan(&self) -> bool {
        self.def.child(Slot::AboveInput).is_some() && self.started.is_some() && !self.dismissed
    }

    pub fn plan(&self) -> Option<&Accordion> {
        self.ui.list(&self.def.child(Slot::AboveInput)?.id)
    }

    pub fn plan_open(&self) -> bool {
        self.plan()
            .and_then(|p| p.reading("steps"))
            .is_some_and(|r| r.expanded)
    }

    pub fn history(&self) -> &Accordion {
        self.ui
            .list(self.def.id(Slot::Body))
            .expect("bound history")
    }

    pub fn focus(&self) -> Focus {
        if self.ui.focused() == Some(self.def.id(Slot::Body)) {
            Focus::History
        } else if self
            .def
            .child(Slot::AboveInput)
            .is_some_and(|n| self.ui.focused() == Some(&n.id))
        {
            Focus::Plan
        } else {
            Focus::Input
        }
    }

    pub fn result(&self) -> usize {
        self.ui.child_row(&self.address("ams")).unwrap_or_default()
    }

    fn address(&self, id: &str) -> Address {
        Address::node(self.def.id(Slot::Body)).occurrence(id)
    }

    pub fn refresh(&mut self) {
        self.entries = if self.def.hosts() {
            story::hosts(self.tick, &self.editor.text())
        } else {
            story::events(
                self.tick,
                &self.prompts,
                self.started.map(|start| self.tick - start),
            )
        };
        self.measure();
    }

    fn submit(&mut self) {
        if !self.ready() || self.editor.text().trim().is_empty() {
            return;
        }
        self.show_top = false;
        if self.def.hosts() {
            self.first();
        } else {
            self.prompts.push(self.editor.text());
            self.editor.set_text("");
            self.started.get_or_insert(self.tick);
            self.refresh();
            if self.ui.enter(self.def.id(Slot::Body)) {
                self.route(Key::End);
                self.ui.back();
            }
        }
    }

    pub fn first(&mut self) {
        if self.ui.visit(self.def.id(Slot::Body)) {
            for _ in 0..self.entries.len() {
                self.route(Key::BackTab);
            }
        }
    }

    fn route(&mut self, key: Key) -> Intent {
        let intent = self.ui.dispatch(key);
        #[cfg(test)]
        self.trace.push(intent.clone());
        intent
    }

    /// Tab traverses occurrences before it leaves the region. Once inside
    /// a table even Tab and End belong to the table until the first Escape.
    pub fn key(&mut self, key: Key) {
        let focus = self.focus();
        if focus == Focus::Input
            && self.accepts_input()
            && (key == Key::Esc
                || (key == Key::Enter && (self.editor.ex().is_some() || self.editor.confirming())))
        {
            self.edit_key(key);
            return;
        }
        let entering_plan = self.has_plan()
            && matches!(
                (focus, key),
                (Focus::Input, Key::BackTab) | (Focus::History, Key::Tab)
            );
        let history_edge =
            self.history().selected_id() == self.entries.last().map(|e| e.item.id.as_str());
        if self.history().focused_child().is_none() {
            match (focus, key) {
                (Focus::Input, Key::BackTab) if entering_plan => {
                    self.ui.enter(self.def.id(Slot::AboveInput));
                    return;
                }
                (Focus::Input, Key::Tab | Key::BackTab | Key::Up | Key::PageUp)
                | (Focus::Plan, Key::BackTab) => {
                    if self.ui.visit(self.def.id(Slot::Body)) && self.history().following() {
                        self.route(Key::End);
                    }
                    return;
                }
                (Focus::Plan, Key::Tab) => {
                    self.ui.back();
                    return;
                }
                (Focus::Plan, Key::Char('d')) if self.progress() == STEPS.len() => {
                    self.dismissed = true;
                    self.measure();
                    return;
                }
                (Focus::History, Key::Home) => {
                    self.first();
                    self.show_top = true;
                    self.measure();
                    return;
                }
                (Focus::History, Key::Tab) if history_edge => {
                    if entering_plan {
                        self.ui.visit(self.def.id(Slot::AboveInput));
                    } else {
                        self.ui.back();
                    }
                    return;
                }
                (Focus::History, Key::Tab | Key::End) => self.show_top = false,
                _ => {}
            }
        }
        let intent = self.route(key);
        self.apply(focus, intent);
    }

    fn apply(&mut self, focus: Focus, intent: Intent) {
        let occurrence = intent.target.as_ref().and_then(|a| a.occurrence.as_deref());
        match (intent.effect, occurrence) {
            (Effect::Edit(k), _) if self.ready() => {
                self.edit_key(k);
                return;
            }
            (Effect::Submit, _) => self.submit(),
            (Effect::List(Action::Entered(_)), Some(id)) => {
                let address = self.address(id);
                let row = self.ui.child_row(&address).unwrap_or_default();
                self.ui.remember(&address, row);
            }
            (Effect::List(Action::Expansion { open: true, .. }), Some(id))
                if focus == Focus::History
                    && self
                        .entries
                        .iter()
                        .any(|e| e.item.id == id && !e.item.active && e.kind != Kind::Table) =>
            {
                // First reopening starts at the beginning, not at the old
                // live tail. Subsequent visits keep the reader's own byte.
                self.anchors.entry(id.to_owned()).or_default();
            }
            (Effect::Child(k), Some(id)) => {
                let address = self.address(id);
                let current = self.ui.child_row(&address).unwrap_or_default();
                let next = match k {
                    Key::Down | Key::PageDown => current + 1,
                    Key::Up | Key::PageUp => current.saturating_sub(1),
                    Key::Home => 0,
                    Key::End => RESULTS.len() - 1,
                    _ => current,
                };
                self.ui.remember(&address, next);
            }
            (Effect::List(Action::Scrolled(row)), Some(id)) if focus == Focus::History => {
                if let Some(e) = self
                    .entries
                    .iter()
                    .find(|e| e.item.id == id && e.kind != Kind::Table)
                {
                    if let Some(line) = e.rows(self.size.0).get(row) {
                        self.anchors.insert(id.to_owned(), line.start);
                    }
                }
            }
            (Effect::List(Action::Following), Some(id)) if focus == Focus::History => {
                self.anchors.remove(id);
            }
            _ => {}
        }
        self.measure();
    }
}
