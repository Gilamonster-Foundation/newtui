//! Markdown bodies for NewtUI document tabs. All I/O belongs to the host.

mod document;
mod editor;
pub use document::MarkdownDoc;
pub use editor::MarkdownEditor;

use content_addressable::RawContentId;
use newtui::{
    components::doc_tabs::{DocTabs, Event, ExternalChange, Mode},
    Component, Flow, Key,
};
use ratatui::{layout::Rect, text::Text, Frame};
use std::collections::BTreeMap;

/// Only Saved means the callback ran successfully.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Save {
    Empty,
    PendingClose,
    Stale,
    Saved,
}

/// Owns one buffer per open id. Keep this model alive across modal dismissals.
#[derive(Default)]
pub struct MarkdownTabs {
    tabs: DocTabs,
    docs: BTreeMap<String, MarkdownDoc>,
}

impl MarkdownTabs {
    pub fn tabs(&self) -> &DocTabs {
        &self.tabs
    }
    pub fn document(&self, id: &str) -> Option<&MarkdownDoc> {
        self.docs.get(id)
    }

    /// Reopening a document activates its existing buffer, even if dirty.
    pub fn open(&mut self, id: &str, title: &str, source: &str) {
        self.docs
            .entry(id.into())
            .or_insert_with(|| MarkdownDoc::new(source));
        self.tabs.open(id, title);
        self.tabs.take_events();
    }

    pub fn external_change(&mut self, id: &str, source: &str) -> Option<ExternalChange> {
        let decision = self.tabs.external_change(id)?;
        if decision == ExternalChange::Reload {
            self.docs.get_mut(id)?.reload(source);
        }
        Some(decision)
    }

    /// Give a pending confirmation exclusive ownership of the next key.
    pub fn handle(&mut self, key: Key) -> Flow {
        if !self.tabs.confirming() {
            if let Some(tab) = self.tabs.active() {
                let doc = self.docs.get_mut(&tab.id).unwrap();
                match tab.mode {
                    Mode::View => doc.navigate(key),
                    Mode::Edit if doc.editor.handle(key) => {
                        doc.current = RawContentId::from_content(doc.source().as_bytes());
                        self.tabs
                            .set_dirty(&tab.id.clone(), doc.current != doc.saved);
                    }
                    Mode::Edit => {}
                }
            }
        }
        let flow = self.tabs.handle(key);
        for event in self.tabs.take_events() {
            if let Event::Closed { id, .. } = event {
                self.docs.remove(&id);
            }
        }
        flow
    }

    /// Refuse a stale save. A failed write leaves the baseline and flags intact.
    pub fn save<E>(&mut self, write: impl FnOnce(&str, &str) -> Result<(), E>) -> Result<Save, E> {
        if !self.tabs.confirming() && self.tabs.active().is_some_and(|t| t.stale) {
            return Ok(Save::Stale);
        }
        self.overwrite(write)
    }

    /// Call only after explicitly resolving a conflict in favor of local edits.
    pub fn overwrite<E>(
        &mut self,
        write: impl FnOnce(&str, &str) -> Result<(), E>,
    ) -> Result<Save, E> {
        if self.tabs.confirming() {
            return Ok(Save::PendingClose);
        }
        let Some(tab) = self.tabs.active() else {
            return Ok(Save::Empty);
        };
        let id = tab.id.clone();
        let doc = self.docs.get_mut(&id).unwrap();
        write(&id, doc.source())?;
        doc.saved = doc.current;
        self.tabs.set_dirty(&id, false);
        self.tabs.clear_stale(&id);
        Ok(Save::Saved)
    }

    pub fn rendered(&mut self) -> Option<&Text<'static>> {
        Some(self.docs.get_mut(&self.tabs.active()?.id)?.rendered())
    }

    /// Fill the rectangle returned by newtui::render_doc_tabs.
    pub fn draw_body(&mut self, frame: &mut Frame<'_>, area: Rect) {
        let Some(tab) = self.tabs.active() else {
            return;
        };
        let doc = self.docs.get_mut(&tab.id).unwrap();
        match tab.mode {
            Mode::Edit => doc.editor.draw(frame, area),
            Mode::View => doc.view(frame, area),
        }
    }
}
