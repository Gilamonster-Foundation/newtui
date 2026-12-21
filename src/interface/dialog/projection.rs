//! Geometry shared by painting and hit testing.
use super::{Alignment, Block, Spec};
use crate::{
    interface::scrollbar::{Axis, Part, Scrollbar, Scrollbars},
    layout::Rect,
};

/// A painted target at a pointer position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// Interior padding or frame.
    Surface,
    /// Body in declaration order.
    Block(usize),
    /// One part of a text block's scroll control.
    Scrollbar(usize, Axis, Part),
    /// Visible response in declaration order.
    Response(usize),
    /// Explicit dismiss affordance.
    Close,
    /// Press to move an explicitly draggable dialog.
    TitleBar,
    /// Resize handle, for host-decoded drags.
    Resize,
}

/// A grant and scroll position for one text block.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// Visible rectangle. Zero height means temporarily clipped.
    pub area: Rect,
    /// First visible visual line.
    pub row: usize,
    /// First visible display column, always zero when wrapped.
    pub column: usize,
    /// Largest allowed starting row.
    pub last_row: usize,
    /// Largest allowed starting column.
    pub last_column: usize,
    bottom_gutter: Option<Rect>,
}

/// A choice shown in the current response strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Button {
    /// Index in the definition, independent of the visible page.
    pub index: usize,
    /// The entire hit target.
    pub area: Rect,
}

/// One projection of a dialog. The host paints precisely these rectangles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    /// The screen or the parent's visible region.
    pub bounds: Rect,
    /// The granted dialog surface.
    pub area: Rect,
    /// Source order, even when some blocks have no room.
    pub blocks: Vec<Window>,
    styles: Scrollbars,
    /// Visible page of responses containing the selection.
    pub buttons: Vec<Button>,
    /// Draggable portion of the title row. Excludes the dismiss button.
    pub title_bar: Option<Rect>,
    /// Top right dismiss target.
    pub close: Option<Rect>,
    /// Bottom right corner if resizing is offered.
    pub grip: Option<Rect>,
}

impl Projection {
    /// Vertical bars sit on the right border. Horizontal bars get one
    /// row below their text, separate from the responses and resize grip.
    #[must_use]
    pub fn scrollbar(&self, index: usize, axis: Axis) -> Option<Scrollbar> {
        let w = self.blocks.get(index)?;
        match axis {
            Axis::Vertical if self.area.width >= 3 => {
                let gutter = Rect {
                    x: self.area.x + self.area.width - 1,
                    y: w.area.y,
                    width: 1,
                    height: w.area.height,
                };
                Scrollbar::new(axis, gutter, w.row, w.last_row, self.styles.vertical?)
            }
            Axis::Vertical => None,
            Axis::Horizontal => Scrollbar::new(
                axis,
                w.bottom_gutter?,
                w.column,
                w.last_column,
                self.styles.horizontal?,
            ),
        }
    }

    /// All visible bars for one block, with their current thumb positions.
    pub fn scrollbars(&self, index: usize) -> impl Iterator<Item = Scrollbar> + '_ {
        [Axis::Vertical, Axis::Horizontal]
            .into_iter()
            .filter_map(move |axis| self.scrollbar(index, axis))
    }

    /// Map an absolute position back to its single topmost target.
    #[must_use]
    pub fn hit(&self, x: u16, y: u16) -> Option<Hit> {
        let inside = |r: Rect| x >= r.x && y >= r.y && x - r.x < r.width && y - r.y < r.height;
        if !inside(self.area) {
            return None;
        }
        if self.close.is_some_and(inside) {
            return Some(Hit::Close);
        }
        if self.title_bar.is_some_and(inside) {
            return Some(Hit::TitleBar);
        }
        if self.grip.is_some_and(inside) {
            return Some(Hit::Resize);
        }
        if let Some(b) = self.buttons.iter().find(|b| inside(b.area)) {
            return Some(Hit::Response(b.index));
        }
        if let Some(i) = self.blocks.iter().position(|w| inside(w.area)) {
            return Some(Hit::Block(i));
        }
        for i in 0..self.blocks.len() {
            for bar in self.scrollbars(i) {
                if let Some(part) = bar.hit(x, y) {
                    return Some(Hit::Scrollbar(i, bar.axis, part));
                }
            }
        }
        Some(Hit::Surface)
    }

    pub(super) fn select(&mut self, selected: usize, count: usize) {
        self.buttons.clear();
        if self.area.width < 8 || self.area.height < 4 || count == 0 {
            return;
        }
        let width = self.area.width - 2;
        let slots = usize::from((width / 12).max(1)).min(count);
        let first = (selected / slots) * slots;
        let shown = slots.min(count - first);
        let mut x = self.area.x + 1;
        for i in 0..shown {
            let columns = (self.area.x + self.area.width - 1 - x) / small(shown - i);
            self.buttons.push(Button {
                index: first + i,
                area: Rect {
                    x,
                    y: self.area.y + self.area.height - 2,
                    width: columns,
                    height: 1,
                },
            });
            x += columns;
        }
    }
}

fn small(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

impl Spec {
    pub(super) fn surface(
        &self,
        bounds: Rect,
        requested: Option<(u16, u16)>,
        position: Option<(u16, u16)>,
    ) -> Rect {
        let (width, height) = requested
            .unwrap_or_else(|| (self.width.fit(bounds.width), self.height.fit(bounds.height)));
        let width = width.min(bounds.width);
        let height = height.min(bounds.height);
        let (room_x, room_y) = (bounds.width - width, bounds.height - height);
        let (dx, dy) = position.unwrap_or(match self.alignment {
            Alignment::Center => (room_x / 2, room_y / 2),
            Alignment::TopLeft => (0, 0),
        });
        Rect {
            x: bounds.x + dx.min(room_x),
            y: bounds.y + dy.min(room_y),
            width,
            height,
        }
    }

    fn frame(&self, bounds: Rect, area: Rect, styles: Scrollbars) -> Projection {
        let right = area.x + area.width;
        let bottom = area.y + area.height;
        let close = (area.width >= 3 && area.height > 0).then(|| Rect {
            x: right - 3,
            y: area.y,
            width: 3,
            height: 1,
        });
        let title_bar = (self.draggable && area.width > 3 && area.height > 0).then(|| Rect {
            x: area.x,
            y: area.y,
            width: area.width - 3,
            height: 1,
        });
        let grip = (self.resizable && area.width >= 4 && area.height >= 2).then(|| Rect {
            x: right - 2,
            y: bottom - 1,
            width: 2,
            height: 1,
        });
        Projection {
            bounds,
            area,
            close,
            title_bar,
            grip,
            blocks: Vec::new(),
            styles,
            buttons: Vec::new(),
        }
    }

    pub(super) fn project(
        &self,
        bounds: Rect,
        area: Rect,
        styles: Scrollbars,
        active: usize,
        offsets: &mut [(usize, usize)],
        mut measure: impl FnMut(&Block, u16) -> (usize, usize),
    ) -> Projection {
        let mut p = self.frame(bounds, area, styles);
        let inside = area.width.saturating_sub(2);
        let rows = if inside == 0 {
            0
        } else {
            area.height
                .saturating_sub(2 + u16::from(!self.responses.is_empty()))
        };
        let sizes: Vec<_> = self
            .blocks
            .iter()
            .map(|block| {
                let width = inside.min(block.max_columns);
                let (cols, lines) = if rows == 0 {
                    (0, 0)
                } else {
                    measure(block, width)
                };
                let last_column = if block.scroll && !block.wrap {
                    cols.saturating_sub(width.into())
                } else {
                    0
                };
                let bottom_bar = styles.horizontal.is_some() && last_column > 0 && width >= 2;
                let rows = small(lines.max(1)).min(block.max_rows);
                Size {
                    width,
                    lines,
                    last_column,
                    bottom_bar,
                    limit: rows.saturating_add(u16::from(bottom_bar)),
                }
            })
            .collect();
        let heights = allocate(rows, active, &sizes);
        let mut y = area.y + area.height.min(1);
        for (i, block) in self.blocks.iter().enumerate() {
            let Size {
                width,
                lines,
                last_column,
                bottom_bar,
                ..
            } = sizes[i];
            // Keep at least one row of text, even on a tiny screen.
            let show_bar = bottom_bar && heights[i] >= 2;
            let height = heights[i] - u16::from(show_bar);
            let last_row = if block.scroll {
                lines.saturating_sub(height.into())
            } else {
                0
            };
            let (row, column) = offsets[i];
            let (row, column) = (row.min(last_row), column.min(last_column));
            // A completely hidden block keeps its place until it can be measured.
            if height > 0 {
                offsets[i] = (row, column);
            }
            let x = area.x + area.width.min(1);
            p.blocks.push(Window {
                area: Rect {
                    x,
                    y,
                    width,
                    height,
                },
                bottom_gutter: show_bar.then(|| Rect {
                    x,
                    y: y + height,
                    width,
                    height: 1,
                }),
                row,
                column,
                last_row,
                last_column,
            });
            y += heights[i];
        }
        p
    }
}

struct Size {
    width: u16,
    lines: usize,
    last_column: usize,
    bottom_bar: bool,
    limit: u16,
}

// Reserve a row for each block before allocating extra rows in declaration
// order. If those rows do not fit, keep the active block visible.
fn allocate(rows: u16, active: usize, sizes: &[Size]) -> Vec<u16> {
    let mut budget = rows;
    let mut heights = vec![0; sizes.len()];
    let start = (active + 1).saturating_sub(rows.into());
    for height in heights.iter_mut().skip(start).take(rows.into()) {
        *height = 1;
        budget -= 1;
    }
    for (h, size) in heights.iter_mut().zip(sizes) {
        let more = budget.min(size.limit.saturating_sub(*h));
        *h += more;
        budget -= more;
    }
    heights
}
