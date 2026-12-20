//! Row budgets and host-owned text. All indexes are in wrapped rows.
use super::{Accordion, Item, Reading};
use std::ops::Range;

/// Presentation of an occurrence, independent of the data it retains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Presentation {
    /// One summary, followed by a bounded live window when open.
    #[default]
    Activity,
    /// The text is the entry. Only overflow needs a disclosure.
    Authored {
        /// Preview limit in wrapped rows. Zero permits scrolling all text.
        preview_rows: u16,
    },
}

/// A measured disclosure on the final row of an authored preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disclosure {
    /// Source row which shares space with the handle.
    pub row: usize,
    /// Maximum space left for text, in terminal cells.
    pub text_cells: usize,
    /// Includes the final visible row if its text is only partly visible.
    pub unread_rows: usize,
}

/// Window before clipping by the enclosing viewport. The host owns text and
/// measures the width of a disclosure using its chosen glyphs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryWindow {
    /// Visible source rows, excluding the summary.
    pub rows: Range<usize>,
    /// An activity or expired entry contributes a separate summary row.
    pub header: bool,
    /// Number of retained wrapped rows, absent for expired content.
    pub total: Option<usize>,
    preview: bool,
}

impl EntryWindow {
    /// Whether the host has released the detail.
    #[must_use]
    pub fn unavailable(&self) -> bool {
        self.total.is_none()
    }

    /// Complete rows before the visible window.
    #[must_use]
    pub fn hidden_before(&self) -> usize {
        self.rows.start
    }

    /// Complete rows following the visible window.
    #[must_use]
    pub fn hidden_after(&self) -> usize {
        self.total.unwrap_or(0).saturating_sub(self.rows.end)
    }

    /// Reserve the handle after the prompt prefix. The host clips to a
    /// grapheme boundary within `text_cells` and retains the original source.
    /// Re-measure the count if the handle displaces part of the last row.
    #[must_use]
    pub fn disclosure(
        &self,
        width: usize,
        last_row_cells: usize,
        handle: impl Fn(usize) -> usize,
    ) -> Option<Disclosure> {
        let row = self.disclosure_row()?;
        let mut unread_rows = self.hidden_after();
        let mut text_cells = width.saturating_sub(handle(unread_rows));
        if last_row_cells > text_cells {
            unread_rows = unread_rows.saturating_add(1);
            text_cells = width.saturating_sub(handle(unread_rows));
        }
        Some(Disclosure {
            row,
            text_cells,
            unread_rows,
        })
    }

    pub(super) fn disclosure_row(&self) -> Option<usize> {
        (self.preview && !self.rows.is_empty()).then(|| self.rows.end - 1)
    }
}

impl Presentation {
    pub(super) fn disclosure_needed(self, rows: usize) -> bool {
        matches!(self, Self::Authored {preview_rows} if preview_rows > 0 && rows > usize::from(preview_rows))
    }

    pub(super) fn inline(self, item: &Item) -> bool {
        matches!(self, Self::Authored { .. }) && item.detail.is_some()
    }

    pub(super) fn scrollable(self, item: &Item, reading: Reading) -> bool {
        reading.expanded || (self.inline(item) && !self.disclosure_needed(item.rows()))
    }
}

impl Accordion {
    /// Entry metadata including an expired body or a headerless preview.
    #[must_use]
    pub fn entry_window(&self, id: &str) -> Option<EntryWindow> {
        self.index(id).map(|i| self.project(i))
    }

    pub(super) fn capacity(&self, i: usize) -> usize {
        if self.presentations[i].inline(&self.items[i]) {
            self.spec.height
        } else {
            self.spec.cap()
        }
    }

    pub(super) fn project(&self, i: usize) -> EntryWindow {
        let item = &self.items[i];
        let r = self.readings[i];
        let presentation = self.presentations[i];
        let count = item.rows();
        let preview = presentation.disclosure_needed(count) && !r.expanded;
        let cap = self.capacity(i);
        let rows = if cap == 0 {
            0..0
        } else if presentation.scrollable(item, r) {
            let start = r.offset.min(count.saturating_sub(cap));
            start..start.saturating_add(cap).min(count)
        } else if let Presentation::Authored { preview_rows } = presentation {
            0..count.min(usize::from(preview_rows)).min(cap)
        } else {
            0..0
        };
        EntryWindow {
            rows,
            header: !presentation.inline(item) && self.spec.height != 0,
            total: item.detail.as_ref().map(|d| d.rows),
            preview,
        }
    }

    /// Restore a host's logical anchor after rewrapping retained text. Stale
    /// sources, live tails and collapsed previews cannot be redirected.
    pub fn restore_row(&mut self, id: &str, source: &str, row: usize) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        let entry = &self.items[i];
        let r = self.readings[i];
        if entry.source() != Some(source) || r.tail || !self.presentations[i].scrollable(entry, r) {
            return false;
        }
        self.readings[i].offset = row.min(entry.rows().saturating_sub(self.capacity(i)));
        true
    }
}
