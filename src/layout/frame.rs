//! Vertical layout for a scrolling body, banner and bottom controls.
//!
//! The host measures its own wrapped lines and maps logical positions back to
//! display rows on reflow. No viewport or scroll position is retained here.
//! Regions use the same half-open bounds as [`super::LayoutTree`], so a host
//! can split any region further using its existing pane proportions.

use super::Rect;
use crate::interface::{Pin, Slot};
use std::ops::Range;

/// A multiline prompt, single-row filter or other bottom control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Editor {
    /// Number of wrapped rows. An empty buffer still needs a cursor row.
    pub rows: usize,
    /// Growth limit. A present editor always requests at least one row.
    pub max_rows: u16,
    /// Wrapped row containing the cursor.
    pub cursor: usize,
}

/// What the host wants to keep visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    /// Scroll steps from launch. The first step past a sticky banner's
    /// leading edge replaces it with one compact row. A scrolling banner
    /// instead leaves one line at a time.
    Flow(usize),
    /// First body row to keep in view after mapping an item and logical
    /// line to the current wrap width. Only clamp at the end of content.
    Body(usize),
    /// Show the latest content, preserving the launch banner while it fits.
    #[default]
    Tail,
}

/// Host measurements in terminal rows. Omit a band with zero or `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Frame {
    /// Height of the full banner at launch.
    pub banner: usize,
    /// What happens when the banner would leave the viewport.
    pub pin: Pin,
    /// Scrollable body. `Some(0)` reserves the body even with no content.
    pub body: Option<usize>,
    /// Requested height of the accessory above the editor.
    pub accessory: usize,
    /// Presence, height and cursor of the bottom control.
    pub editor: Option<Editor>,
}

/// One assignment. Only the occupied rows have hit targets.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Region {
    /// Terminal coordinates including the viewport offset.
    pub area: Rect,
    /// Half-open visible range in the host's source.
    pub rows: Range<usize>,
}

impl Region {
    fn new(area: Rect, offset: usize, total: usize) -> Self {
        let start = offset.min(total);
        Self {
            area,
            rows: start..start.saturating_add(usize::from(area.height)).min(total),
        }
    }

    /// Project an absolute pointer location back to a source row.
    #[must_use]
    pub fn row_at(&self, x: u16, y: u16) -> Option<usize> {
        let dx = x.checked_sub(self.area.x)?;
        let dy = y.checked_sub(self.area.y)?;
        let row = self.rows.start.checked_add(usize::from(dy))?;
        (dx < self.area.width && dy < self.area.height && self.rows.contains(&row)).then_some(row)
    }
}

/// The complete drawing and pointer plan for this viewport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    /// Draw the single compact status line instead of the full banner.
    pub compact: bool,
    /// Full, partially visible, compact or absent header.
    pub banner: Region,
    /// Remaining central area.
    pub body: Region,
    /// Optional rows directly above the bottom control.
    pub accessory: Region,
    /// Bottom area with the cursor in its visible range.
    pub editor: Region,
}

impl Projection {
    /// Assignment by the same slot used in a frame definition.
    #[must_use]
    pub fn region(&self, slot: Slot) -> &Region {
        match slot {
            Slot::Header => &self.banner,
            Slot::Body => &self.body,
            Slot::AboveInput => &self.accessory,
            Slot::Footer => &self.editor,
        }
    }

    /// Return the slot and source row, using exactly the rendered geometry.
    #[must_use]
    pub fn hit(&self, x: u16, y: u16) -> Option<(Slot, usize)> {
        [Slot::Header, Slot::Body, Slot::AboveInput, Slot::Footer]
            .into_iter()
            .find_map(|slot| self.region(slot).row_at(x, y).map(|row| (slot, row)))
    }
}

impl Frame {
    /// Allocate one editor row, one body row and one status row when present,
    /// then the accessory, extra editor rows and the full banner. Spare rows
    /// belong to the body. A zero-width viewport grants no rows.
    #[must_use]
    pub fn project(self, viewport: Rect, anchor: Anchor) -> Projection {
        let area = viewport.normalized();
        let height = if area.width == 0 { 0 } else { area.height };
        let content = self.body.unwrap_or(0);
        let wanted = self
            .editor
            .map_or(0, |e| e.rows.max(1).min(usize::from(e.max_rows.max(1))));
        let overflow = content
            .saturating_add(self.banner)
            .saturating_add(self.accessory)
            .saturating_add(wanted)
            .saturating_sub(usize::from(height));
        let (skip, body_offset, pinned) = self.offsets(anchor, overflow);

        let mut spare = height;
        let mut editor = grant(&mut spare, usize::from(self.editor.is_some()));
        let mut body = grant(&mut spare, usize::from(self.body.is_some()));
        let visible = self.banner.saturating_sub(skip);
        let mut banner = grant(&mut spare, usize::from(visible > 0));
        let accessory = grant(&mut spare, self.accessory);
        editor += grant(&mut spare, wanted.saturating_sub(1));
        let compact = banner > 0 && (pinned || visible > usize::from(spare) + 1);
        if !compact && banner > 0 {
            banner += grant(&mut spare, visible.saturating_sub(1));
        }
        if self.body.is_some() {
            body += spare;
        }
        let first = body_offset.min(content.saturating_sub(usize::from(body)));
        let bottom = area.y + height;
        let rect = |y, height| Rect { y, height, ..area };
        let (cursor, lines) = self.editor.map_or((0, 0), |e| {
            (e.cursor.min(e.rows.saturating_sub(1)), e.rows.max(1))
        });
        let top = cursor.saturating_add(1).saturating_sub(usize::from(editor));
        Projection {
            compact,
            banner: Region::new(
                rect(area.y, banner),
                if compact { 0 } else { skip },
                self.banner,
            ),
            body: Region::new(rect(area.y + banner, body), first, content),
            accessory: Region::new(
                rect(bottom - editor - accessory, accessory),
                0,
                self.accessory,
            ),
            editor: Region::new(rect(bottom - editor, editor), top, lines),
        }
    }

    fn offsets(self, anchor: Anchor, overflow: usize) -> (usize, usize, bool) {
        let sticky = self.banner > 0 && self.pin == Pin::OnReach;
        match anchor {
            Anchor::Flow(0) => (0, 0, false),
            Anchor::Flow(n) if sticky => (0, n - 1, true),
            Anchor::Flow(n) => (n.min(self.banner), n.saturating_sub(self.banner), false),
            Anchor::Body(n) if sticky => (0, n, true),
            Anchor::Body(n) => (self.banner, n, false),
            Anchor::Tail if sticky => (0, usize::MAX, overflow > 0),
            Anchor::Tail => (overflow.min(self.banner), usize::MAX, false),
        }
    }
}

fn grant(spare: &mut u16, requested: usize) -> u16 {
    let granted = (*spare).min(u16::try_from(requested).unwrap_or(u16::MAX));
    *spare -= granted;
    granted
}
