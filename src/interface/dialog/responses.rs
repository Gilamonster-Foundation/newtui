//! Arrange responses independently of the host's input bindings and results.
use super::{Button, Projection};
use crate::{interface::scrollbar::Axis, layout::Rect};

/// How to present a dialog's ordered responses. The host supplies cell
/// widths so the same control works with different text renderers.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ResponseLayout {
    /// One row with equal slots. The original dialog behavior.
    #[default]
    Horizontal,
    /// One full-width choice per row, up to half the interior height.
    Vertical,
    /// Use one row when every choice fits. Otherwise use one column.
    Auto {
        /// Width of the widest caption, including padding and any cursor.
        min_width: u16,
    },
}

/// Navigation on the bottom border of a paged response group. These
/// targets move the selection. Neither target can accept a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponsePage {
    /// Last response on the preceding page, if any.
    pub previous: Option<Button>,
    /// First response on the following page, if any.
    pub next: Option<Button>,
    /// Number of responses, including those outside the current page.
    pub total: usize,
}

impl ResponsePage {
    /// The index a page control reveals at these absolute coordinates.
    #[must_use]
    pub fn target(self, x: u16, y: u16) -> Option<usize> {
        [self.previous, self.next]
            .into_iter()
            .flatten()
            .find(|b| b.area.y == y && x >= b.area.x && x - b.area.x < b.area.width)
            .map(|b| b.index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Responses {
    axis: Axis,
    rows: u16,
    slots: usize,
    count: usize,
    page_controls: bool,
}

impl Responses {
    pub(super) fn arrange(layout: Option<ResponseLayout>, area: Rect, count: usize) -> Self {
        use ResponseLayout::{Auto, Vertical};
        let width = area.width.saturating_sub(2);
        let axis = match layout.unwrap_or_default() {
            Vertical => Axis::Vertical,
            Auto { min_width } if count > usize::from(width / min_width.max(12)) => Axis::Vertical,
            _ => Axis::Horizontal,
        };
        let (slots, rows) = if count == 0 {
            (0, 0)
        } else if axis == Axis::Horizontal {
            (usize::from((width / 12).max(1)).min(count), 1)
        } else {
            // Leave the other half for the request, including a fixed hint.
            let available = (area.height.saturating_sub(2) / 2).max(1);
            let rows = available.min(u16::try_from(count).unwrap_or(u16::MAX));
            (usize::from(rows), rows)
        };
        Responses {
            axis,
            rows,
            slots,
            count,
            page_controls: layout.is_some(),
        }
    }
}

impl Projection {
    /// Axis chosen for this frame, after automatic layout and resizing.
    #[must_use]
    pub fn response_axis(&self) -> Axis {
        self.responses.axis
    }

    /// Rows reserved above the lower border for the entire button group.
    #[must_use]
    pub fn response_rows(&self) -> u16 {
        self.responses.rows
    }

    /// When some responses are offscreen, paint the available navigation
    /// targets on the bottom border. Their rectangles exclude the resize grip.
    #[must_use]
    pub fn response_page(&self) -> Option<ResponsePage> {
        let first = self.buttons.first()?.index;
        let end = first + self.buttons.len();
        let total = self.responses.count;
        if !self.responses.page_controls || self.buttons.len() == total {
            return None;
        }
        let area = self.area;
        let width = if area.width >= 10 { 3 } else { 1 };
        let control = |index, x| Button {
            index,
            area: Rect {
                x,
                y: area.y + area.height - 1,
                width,
                height: 1,
            },
        };
        Some(ResponsePage {
            previous: first.checked_sub(1).map(|i| control(i, area.x + 1)),
            next: (end < total).then(|| control(end, area.x + area.width - 2 - width)),
            total,
        })
    }

    pub(super) fn select(&mut self, selected: usize) {
        self.buttons.clear();
        let Responses {
            axis,
            slots,
            rows,
            count,
            ..
        } = self.responses;
        if self.area.width < 8 || self.area.height < 4 || slots == 0 {
            return;
        }
        let first = (selected / slots) * slots;
        let shown = slots.min(count - first);
        let mut x = self.area.x + 1;
        let mut y = self.area.y + self.area.height - 1 - rows;
        for i in 0..shown {
            let width = if axis == Axis::Vertical {
                self.area.width - 2
            } else {
                (self.area.x + self.area.width - 1 - x)
                    / u16::try_from(shown - i).unwrap_or(u16::MAX)
            };
            self.buttons.push(Button {
                index: first + i,
                area: Rect {
                    x,
                    y,
                    width,
                    height: 1,
                },
            });
            if axis == Axis::Vertical {
                y += 1;
            } else {
                x += width;
            }
        }
    }
}
