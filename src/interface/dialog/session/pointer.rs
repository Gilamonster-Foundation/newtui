use super::{Dialog, Step};
use crate::{
    interface::{
        dialog::{Alignment, Hit},
        scrollbar::{Axis, Part, Scrollbar, Scrollbars},
    },
    layout::Rect,
};

#[derive(Clone, Copy)]
pub(super) enum Drag {
    Thumb { index: usize, bar: Scrollbar },
    Title(Anchor),
    Corner(Anchor),
}

// Always measure displacement from the press, even after a redraw or
// motion beyond the edge of the available area.
#[derive(Clone, Copy)]
pub(super) struct Anchor {
    x: u16,
    y: u16,
    area: Rect,
    bounds: Rect,
}

impl Anchor {
    fn origin(self) -> (u16, u16) {
        (self.area.x - self.bounds.x, self.area.y - self.bounds.y)
    }

    fn moved(self, x: u16, y: u16) -> (u16, u16) {
        let (dx, dy) = self.origin();
        (
            shift(dx, x, self.x, 1).min(self.bounds.width - self.area.width),
            shift(dy, y, self.y, 1).min(self.bounds.height - self.area.height),
        )
    }
}

fn shift(start: u16, at: u16, press: u16, factor: i32) -> u16 {
    let n = i32::from(start) + factor * (i32::from(at) - i32::from(press));
    u16::try_from(n.max(0)).unwrap_or(u16::MAX)
}

impl<T> Dialog<'_, T> {
    /// Opt into scrollbars by axis. Reproject after changing the styles and
    /// paint the bars returned by the projection for each overflowing block.
    pub fn set_scrollbars(&mut self, styles: Scrollbars) {
        if self.styles != styles {
            self.release();
            self.styles = styles;
            self.view = None;
        }
    }

    /// A primary pointer press in absolute coordinates. The host forwards
    /// subsequent motion to [`Self::drag`] and button-up to [`Self::release`].
    pub fn click(&mut self, x: u16, y: u16) -> Step<T> {
        self.release();
        let Some(view) = self.view.as_ref().filter(|_| self.values.is_some()) else {
            return Step::Handled;
        };
        let anchor = Anchor {
            x,
            y,
            area: view.area,
            bounds: view.bounds,
        };
        match view.hit(x, y) {
            None if !self.spec.modal => {
                self.focused = false;
                let intent = self.runtime.click(x, y);
                self.invalidate_moved();
                return Step::Background(intent);
            }
            None => return Step::Handled,
            Some(Hit::Close) => return self.finish(None),
            Some(Hit::Response(index)) => return self.finish(Some(index)),
            Some(Hit::Block(i)) => self.active = i,
            Some(Hit::Scrollbar(index, axis, part)) => {
                self.active = index;
                let Some(bar) = view.scrollbar(index, axis) else {
                    return Step::Handled;
                };
                match part {
                    Part::Backward | Part::Forward => {
                        let step = if part == Part::Backward { -1 } else { 1 };
                        match axis {
                            Axis::Vertical => self.scroll(step, 0),
                            Axis::Horizontal => self.scroll(0, step),
                        }
                    }
                    Part::Track => self.seek(index, axis, bar.seek(x, y)),
                    Part::Thumb => self.drag = Some(Drag::Thumb { index, bar }),
                }
            }
            Some(Hit::TitleBar) => self.drag = Some(Drag::Title(anchor)),
            Some(Hit::Resize) => self.drag = Some(Drag::Corner(anchor)),
            Some(Hit::Surface) => {
                if let Some(index) = view.response_page().and_then(|page| page.target(x, y)) {
                    self.selected = index;
                    if let Some(p) = &mut self.view {
                        p.select(index);
                    }
                }
            }
        }
        self.focused = true;
        Step::Handled
    }

    fn seek(&mut self, index: usize, axis: Axis, offset: usize) {
        if let Some(v) = &mut self.view {
            let w = &mut v.blocks[index];
            match axis {
                Axis::Vertical => w.row = offset.min(w.last_row),
                Axis::Horizontal => w.column = offset.min(w.last_column),
            }
            self.offsets[index] = (w.row, w.column);
        }
    }

    /// Drag a captured title bar, thumb or corner, even outside the original
    /// target. Motion alone can never choose a response or edit a draft.
    pub fn drag(&mut self, x: u16, y: u16) {
        match self.drag {
            Some(Drag::Thumb { index, bar }) => self.seek(index, bar.axis, bar.drag_to(x, y)),
            Some(Drag::Title(press)) => {
                let position = press.moved(x, y);
                if self.position.is_some() || position != press.origin() {
                    self.position = Some(position);
                    self.view = None;
                }
            }
            Some(Drag::Corner(press)) => {
                let centered = self.spec.alignment == Alignment::Center && self.position.is_none();
                let factor = if centered { 2 } else { 1 };
                let mut width = shift(press.area.width, x, press.x, factor);
                let mut height = shift(press.area.height, y, press.y, factor);
                if self.position.is_some() {
                    // Keep the actual top-left corner fixed after a move.
                    let (dx, dy) = press.origin();
                    self.position = Some((dx, dy));
                    width = width.min(press.bounds.width - dx);
                    height = height.min(press.bounds.height - dy);
                }
                self.request_size(width, height);
            }
            None => {}
        }
    }

    /// End capture on button-up, focus loss or cancellation.
    pub fn release(&mut self) {
        self.drag = None;
    }

    /// Scroll only the block under the pointer. Returns false only for an
    /// outside wheel event that the host may route to another control.
    pub fn wheel(&mut self, x: u16, y: u16, rows: isize) -> bool {
        self.scroll_at(x, y, rows, 0)
    }

    /// Scroll the pointed block on either axis. A wrapped block ignores
    /// horizontal motion. A vertical wheel over a bottom bar pans instead.
    /// Return false only for a routable outside event.
    pub fn scroll_at(&mut self, x: u16, y: u16, rows: isize, columns: isize) -> bool {
        self.release();
        let Some(view) = self.view.as_ref().filter(|_| self.values.is_some()) else {
            return true;
        };
        let hit = view.hit(x, y);
        match hit {
            None => self.spec.modal,
            Some(Hit::Block(index) | Hit::Scrollbar(index, _, _))
                if self.spec.blocks[index].scroll =>
            {
                self.active = index;
                if columns == 0 && matches!(hit, Some(Hit::Scrollbar(_, Axis::Horizontal, _))) {
                    self.scroll(0, rows);
                } else {
                    self.scroll(rows, columns);
                }
                true
            }
            Some(_) => true,
        }
    }
}
