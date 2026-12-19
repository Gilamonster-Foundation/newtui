//! Host-owned documents, with one active tab and one possible close prompt.
//! Drain events after each input. Escape outside a prompt dismisses the surface
//! and leaves all tabs intact. Keep the model alive while it is hidden.

use crate::{Component, Fingerprint, Flow, Key, Row, View};

/// Which body the host should show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Render the document.
    View,
    /// Edit the source.
    Edit,
}

/// Metadata only. The model exposes its tabs by shared reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    /// Stable key supplied by the host.
    pub id: String,
    /// Display label. Two documents can have the same title.
    pub title: String,
    /// Per-document presentation.
    pub mode: Mode,
    /// Unsaved local work.
    pub dirty: bool,
    /// A newer external version is available.
    pub stale: bool,
}

/// What the host should do when a document changes elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalChange {
    /// Replace clean content.
    Reload,
    /// Keep local edits and warn the operator.
    Conflict,
}

/// Outputs in transition order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A newly opened or existing tab gained focus.
    Activated(String),
    /// Switch the visible body.
    ModeChanged {
        /// Document key.
        id: String,
        /// New mode.
        mode: Mode,
    },
    /// Await an explicit decision about unsaved work.
    CloseRequested(String),
    /// Release the associated buffer.
    Closed {
        /// Removed document.
        id: String,
        /// True only for an accepted dirty close.
        discarded: bool,
    },
    /// Keep the document.
    ConfirmDeclined(String),
}

/// Ordered document metadata. The index is zero when empty, in bounds otherwise.
/// The pending prompt always belongs to the active tab.
#[derive(Debug, Clone, Default)]
pub struct DocTabs {
    tabs: Vec<Tab>,
    index: usize,
    confirming: bool,
    events: Vec<Event>,
}

impl DocTabs {
    /// Tabs in display order.
    #[must_use]
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    /// The focused document, if any.
    #[must_use]
    pub fn active(&self) -> Option<&Tab> {
        self.tabs.get(self.index)
    }

    /// Whether the next key answers a close request.
    #[must_use]
    pub fn confirming(&self) -> bool {
        self.confirming
    }

    /// Drain outputs. Already emitted events never influence a subsequent key.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    /// Activate an existing id unchanged or append a clean document in View.
    /// Opening cancels any outstanding close prompt.
    pub fn open(&mut self, id: &str, title: &str) {
        self.decline();
        if let Some(i) = self.position(id) {
            if i != self.index {
                self.activate(i);
            }
        } else {
            self.tabs.push(Tab {
                id: id.into(),
                title: title.into(),
                mode: Mode::View,
                dirty: false,
                stale: false,
            });
            self.activate(self.tabs.len() - 1);
        }
    }

    /// Update the saved status. Saving the pending document cancels its prompt.
    pub fn set_dirty(&mut self, id: &str, dirty: bool) {
        if let Some(i) = self.position(id) {
            if i == self.index && !dirty {
                self.decline();
            }
            self.tabs[i].dirty = dirty;
        }
    }

    /// Flag an external revision without replacing local edits.
    pub fn mark_stale(&mut self, id: &str) {
        if let Some(i) = self.position(id) {
            self.tabs[i].stale = true;
        }
    }

    /// Clear the warning after the host resolves a conflict.
    pub fn clear_stale(&mut self, id: &str) {
        if let Some(i) = self.position(id) {
            self.tabs[i].stale = false;
        }
    }

    /// Decide whether to reload. Ignore notifications for closed documents.
    pub fn external_change(&mut self, id: &str) -> Option<ExternalChange> {
        let tab = self.tabs.iter_mut().find(|tab| tab.id == id)?;
        tab.stale = tab.dirty;
        Some(if tab.dirty {
            ExternalChange::Conflict
        } else {
            ExternalChange::Reload
        })
    }

    fn activate(&mut self, i: usize) {
        self.index = i;
        if let Some(tab) = self.active() {
            self.events.push(Event::Activated(tab.id.clone()));
        }
    }

    fn decline(&mut self) {
        if std::mem::take(&mut self.confirming) {
            self.events
                .push(Event::ConfirmDeclined(self.tabs[self.index].id.clone()));
        }
    }

    fn remove_active(&mut self) {
        let tab = self.tabs.remove(self.index);
        self.confirming = false;
        self.events.push(Event::Closed {
            id: tab.id,
            discarded: tab.dirty,
        });
        self.activate(self.index.min(self.tabs.len().saturating_sub(1)));
    }
}

impl Component for DocTabs {
    fn handle(&mut self, key: Key) -> Flow {
        if self.confirming {
            if key == Key::Enter {
                self.remove_active();
            } else {
                self.decline();
            }
            return Flow::Stay;
        }
        if key == Key::Esc {
            return Flow::Close(false);
        }
        let count = self.tabs.len();
        let Some(tab) = self.tabs.get_mut(self.index) else {
            return Flow::Stay;
        };
        match key {
            Key::Tab if count > 1 => self.activate((self.index + 1) % count),
            Key::BackTab if count > 1 => self.activate((self.index + count - 1) % count),
            Key::Ctrl('e') => {
                tab.mode = match tab.mode {
                    Mode::View => Mode::Edit,
                    Mode::Edit => Mode::View,
                };
                self.events.push(Event::ModeChanged {
                    id: tab.id.clone(),
                    mode: tab.mode,
                });
            }
            Key::Ctrl('w') if tab.dirty => {
                self.confirming = true;
                self.events.push(Event::CloseRequested(tab.id.clone()));
            }
            Key::Ctrl('w') => self.remove_active(),
            _ => {}
        }
        Flow::Stay
    }

    fn view(&self) -> View {
        let mut view = View::titled("Documents");
        for (i, tab) in self.tabs.iter().enumerate() {
            let note = match (tab.dirty, tab.stale) {
                (true, true) => "Unsaved, stale",
                (true, false) => "Unsaved",
                (false, true) => "Stale",
                _ => "",
            };
            let mode = match tab.mode {
                Mode::View => "View",
                Mode::Edit => "Edit",
            };
            let row = Row::new(&tab.title, mode).note(note);
            view = view.row(if i == self.index { row.selected() } else { row });
        }
        view.footer(if self.confirming {
            "Discard unsaved changes? Enter discards, any other key keeps"
        } else if self.tabs.is_empty() {
            "No open documents"
        } else {
            "Tab switch   Ctrl+E view/edit   Ctrl+W close"
        })
    }

    fn fingerprint(&self) -> Fingerprint {
        // Rows include focus, mode and both flags. The footer includes the prompt.
        self.tabs
            .iter()
            .fold(Fingerprint::of_view(&self.view()), |fp, tab| {
                fp.and(&tab.id)
            })
    }
}
