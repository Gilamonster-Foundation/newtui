use super::{Accordion, FoldRow};
use crate::{Component, Fingerprint, Flow, Key, Row, View};

/// Immediate host-facing result. No event queue needs draining.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// No binding or no available target.
    Ignored,
    /// Keyboard target changed.
    Selected(String),
    /// Explicit expansion choice, including pinning an already open body.
    Expansion {
        /// Occurrence key.
        id: String,
        /// New choice.
        open: bool,
    },
    /// The selected body's top row changed.
    Scrolled(usize),
    /// Following the latest activity again.
    Following,
    /// The selected interactive body now has focus.
    Entered(String),
    /// Forward this input to the host-owned child.
    Child {
        /// Occurrence key.
        id: String,
        /// Forwarded input.
        key: Key,
    },
    /// Keyboard focus returned from a child to its header.
    Returned,
    /// Relinquish focus to the enclosing component.
    Leave,
}

impl Accordion {
    /// Handle a click at a zero-based viewport row. Body clicks belong to the host.
    pub fn click(&mut self, row: usize) -> Action {
        let item = match self.layout().get(row).copied() {
            Some(FoldRow::Header { item, .. }) => item,
            Some(FoldRow::Body { item, line, .. })
                if self.project(item).disclosure_row() == Some(line) =>
            {
                item
            }
            _ => return Action::Ignored,
        };
        self.selected = Some(item);
        self.child = false;
        self.expand(item, !self.readings[item].expanded)
    }

    fn expand(&mut self, i: usize, open: bool) -> Action {
        let p = self.presentations[i];
        if p.inline(&self.items[i]) && !p.disclosure_needed(self.items[i].rows()) {
            return Action::Ignored;
        }
        self.following = false;
        let row = self.anchor_row();
        let item = &self.items[i];
        let action = if item.detail.is_some() {
            self.readings[i].expanded = open;
            self.readings[i].manual = Some(open);
            Action::Expansion {
                id: item.id.clone(),
                open,
            }
        } else {
            Action::Selected(item.id.clone())
        };
        self.reflow(row);
        action
    }

    fn select(&mut self, i: usize) -> Action {
        self.following = false;
        self.selected = Some(i);
        self.reflow(None);
        Action::Selected(self.items[i].id.clone())
    }

    fn advance(&mut self, i: usize, key: Key) -> Action {
        let forward = matches!(key, Key::Down | Key::PageDown | Key::Tab);
        let page = matches!(key, Key::PageDown | Key::PageUp);
        let cap = self.capacity(i);
        let reading = &mut self.readings[i];
        if !matches!(key, Key::Tab | Key::BackTab)
            && self.presentations[i].scrollable(&self.items[i], *reading)
            && cap > 0
        {
            let step = if page { cap } else { 1 };
            let max = self.items[i].rows().saturating_sub(cap);
            let next = if forward {
                reading.offset.saturating_add(step).min(max)
            } else {
                reading.offset.saturating_sub(step)
            };
            if next != reading.offset {
                reading.offset = next;
                reading.tail = self.items[i].active && next == max;
                self.following = false;
                self.reflow(None);
                return Action::Scrolled(next);
            }
        }
        let next = if page {
            let mut list = self.geometry();
            list.page(forward);
            list.selected().unwrap_or(i)
        } else if forward {
            (i + 1).min(self.items.len() - 1)
        } else {
            i.saturating_sub(1)
        };
        self.select(next)
    }

    /// Drive a key and receive a typed action. Use this entry point for
    /// composition. The first Escape leaves an entered body, the next exits.
    pub fn dispatch(&mut self, key: Key) -> Action {
        if key == Key::Esc {
            return if std::mem::take(&mut self.child) {
                Action::Returned
            } else {
                Action::Leave
            };
        }
        if self.items.is_empty() {
            return Action::Ignored;
        }
        if let Some(id) = self.focused_child() {
            return Action::Child {
                id: id.to_string(),
                key,
            };
        }
        if key == Key::End {
            let i = self.latest();
            self.following = true;
            self.selected = Some(i);
            self.readings[i].tail = true;
            self.reflow(None);
            return Action::Following;
        }
        let Some(i) = self.selected else {
            return match key {
                Key::Down | Key::Tab | Key::PageDown => self.select(0),
                Key::Up | Key::BackTab | Key::PageUp => self.select(self.items.len() - 1),
                _ => Action::Ignored,
            };
        };
        match key {
            Key::Enter | Key::Char(' ') => self.expand(i, !self.readings[i].expanded),
            Key::Left | Key::Right => self.expand(i, key == Key::Right),
            Key::Tab | Key::BackTab | Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                self.advance(i, key)
            }
            Key::Char('i') if self.can_enter(i) => {
                self.child = true;
                self.following = false;
                self.reflow(None);
                Action::Entered(self.items[i].id.clone())
            }
            _ => Action::Ignored,
        }
    }
}

impl Component for Accordion {
    fn handle(&mut self, key: Key) -> Flow {
        if self.dispatch(key) == Action::Leave {
            Flow::Close(false)
        } else {
            Flow::Stay
        }
    }

    fn view(&self) -> View {
        let mut view = View::titled("Accordion");
        for (i, (item, r)) in self.items.iter().zip(&self.readings).enumerate() {
            let state = if item.detail.is_none() {
                "Unavailable"
            } else if item.rows() == 0 {
                "Empty"
            } else if self.presentations[i].inline(item)
                && !self.presentations[i].disclosure_needed(item.rows())
            {
                "Text"
            } else if r.expanded {
                "Open"
            } else {
                "Closed"
            };
            let mut row = Row::new(&item.summary, &item.status).note(state);
            row.selected = self.selected == Some(i);
            row.adjustable = item.detail.is_some() && state != "Text";
            view = view.row(row);
        }
        view.footer(if self.child {
            "Esc returns to header"
        } else if self.following {
            "Following latest"
        } else {
            "Reading   End follows latest"
        })
    }

    fn fingerprint(&self) -> Fingerprint {
        let s = self.spec;
        let mut fp = Fingerprint::of_view(&self.view())
            .and(self.top)
            .and(self.following)
            .and(self.child)
            .and(s.height)
            .and(s.window)
            .and(s.follow_latest)
            .and(s.expand_on_start)
            .and(s.on_finish as u8);
        for ((item, r), presentation) in self
            .items
            .iter()
            .zip(&self.readings)
            .zip(&self.presentations)
        {
            fp = match presentation {
                super::Presentation::Activity => fp.and("activity"),
                super::Presentation::Authored { preview_rows } => {
                    fp.and("authored").and(preview_rows)
                }
            };
            fp = fp
                .and(&item.id)
                .and(item.active)
                .and(item.detail.is_some())
                .and(item.source().unwrap_or_default())
                .and(item.rows())
                .and(item.detail.as_ref().is_some_and(|d| d.interactive))
                .and(r.expanded)
                .and(r.manual.is_some())
                .and(r.manual.unwrap_or_default())
                .and(r.offset)
                .and(r.tail);
        }
        fp
    }
}
