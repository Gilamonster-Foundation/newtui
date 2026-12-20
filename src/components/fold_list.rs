//! Frames that fold in place, each behind a bounded, scrollable window.
//!
//! The host owns every body: it supplies a row count per item and draws the
//! rows this component names. An expanded item never shows more than its
//! window, and the whole list never leaves its viewport, so unfolding long
//! output scrolls inside a frame instead of pushing its neighbours off screen.
//! Text, wrapping, glyphs and colour stay with the host.

use core::ops::Range;

use crate::{Component, Fingerprint, Flow, Key, Row, View};

/// Row budgets chosen by the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FoldLimits {
    /// Visible rows of the whole list; zero makes no visibility claim.
    pub height: usize,
    /// Most body rows an expanded item shows at once.
    pub window: usize,
    /// Most body rows a collapsed item previews.
    pub preview: usize,
}

/// What an item's frame currently shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoldState {
    /// The whole body fits its preview; there is nothing to fold.
    Plain,
    /// A preview and a count of the rows it hides.
    Collapsed,
    /// A window over the body.
    Expanded,
}

/// One cell of an expanded frame's scrollbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarCell {
    /// The body fits its window; draw no scrollbar.
    None,
    /// Scrollbar track outside the thumb.
    Track,
    /// The thumb: where the window sits in the body.
    Thumb,
}

/// One visible row of the list, in drawing order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoldRow {
    /// An item's title row.
    Header {
        /// Host item index.
        item: usize,
        /// Whether the keyboard acts on this item.
        selected: bool,
        /// What the frame below this header shows.
        state: FoldState,
    },
    /// One host-owned body row.
    Body {
        /// Host item index.
        item: usize,
        /// Zero-based row of that item's body.
        line: usize,
        /// The scrollbar cell beside this row.
        bar: BarCell,
    },
    /// A collapsed item's count of body rows it does not show.
    Hint {
        /// Host item index.
        item: usize,
        /// Body rows outside the preview.
        hidden: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Item {
    rows: usize,
    offset: usize,
    expanded: bool,
    live: bool,
    // An authored preview occupies exactly these rows, with no separate header.
    inline: Option<usize>,
}

/// Selection, folding and scrolling over host-owned bodies.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FoldList {
    items: Vec<Item>,
    selected: usize,
    top: usize,
    limits: FoldLimits,
}

/// The rows of a `window`-row scrollbar track covered by its thumb.
///
/// `None` when `total` rows fit the window. The thumb touches an end of a
/// track of three or more rows only when the content is at that end, so a
/// reader can tell "more above" from "at the top" without counting.
#[must_use]
pub fn thumb(total: usize, window: usize, offset: usize) -> Option<Range<usize>> {
    if window == 0 || total <= window {
        return None;
    }
    let max_offset = total - window;
    let offset = offset.min(max_offset);
    // Evaluated in u128; the quotients cannot exceed `window`.
    let fit = |value: u128| usize::try_from(value).unwrap_or(usize::MAX);
    let len = fit(window as u128 * window as u128 / total as u128).max(1);
    let track = window - len;
    let scaled = fit(offset as u128 * track as u128 / max_offset as u128);
    let start = if offset == 0 {
        0
    } else if offset == max_offset {
        track
    } else if track >= 2 {
        scaled.clamp(1, track - 1)
    } else {
        0
    };
    Some(start..start + len)
}

impl FoldList {
    // An Accordion has already decided which bodies are open. A folded
    // frame contributes just a header, with its count drawn inside it.
    pub(super) fn from_windows(
        limits: FoldLimits,
        windows: impl Iterator<Item = (usize, usize, Option<usize>)>,
        selected: usize,
        top: usize,
    ) -> Self {
        let items = windows
            .map(|(rows, offset, inline)| Item {
                inline,
                rows,
                offset,
                expanded: rows > 0,
                live: false,
            })
            .collect();
        Self {
            items,
            selected,
            top,
            limits,
        }
    }

    // Preserve a header's screen row through a geometry change, clamping
    // only as needed to keep the selected frame and viewport in bounds.
    pub(super) fn anchor(&mut self, row: Option<usize>) {
        if let Some(row) = row {
            self.top = self.start(self.selected).saturating_sub(row);
        }
        self.keep_visible();
    }

    /// Finished items with the given body row counts, the first one selected.
    #[must_use]
    pub fn new(rows: impl IntoIterator<Item = usize>, limits: FoldLimits) -> Self {
        let items = rows
            .into_iter()
            .map(|rows| Item {
                inline: None,
                rows,
                offset: 0,
                expanded: false,
                live: false,
            })
            .collect();
        let mut list = Self {
            items,
            selected: 0,
            top: 0,
            limits,
        };
        list.keep_visible();
        list
    }

    /// Full bounded keyboard vocabulary, including ignored-key witnesses.
    #[must_use]
    pub fn alphabet() -> Vec<Key> {
        vec![
            Key::Up,
            Key::Down,
            Key::PageUp,
            Key::PageDown,
            Key::Home,
            Key::End,
            Key::Tab,
            Key::BackTab,
            Key::Enter,
            Key::Char(' '),
            Key::Left,
            Key::Right,
            Key::Esc,
            Key::Backspace,
            Key::Char('x'),
            Key::Ctrl('x'),
            Key::Other,
        ]
    }

    /// Append a finished item and return its index.
    pub fn push(&mut self, rows: usize) -> usize {
        self.append(rows, false)
    }

    /// Append an item whose body is still growing and return its index.
    pub fn push_live(&mut self, rows: usize) -> usize {
        self.append(rows, true)
    }

    /// Report an item's new row count: more output, or the same output
    /// wrapped at a new width. A live window at the tail follows it; any
    /// other window keeps its place.
    pub fn set_rows(&mut self, item: usize, rows: usize) {
        let cap = self.cap();
        let Some(entry) = self.items.get_mut(item) else {
            return;
        };
        let follow = entry.live && entry.offset == entry.rows - entry.rows.min(cap);
        entry.rows = rows;
        let max = rows - rows.min(cap);
        entry.offset = if follow { max } else { entry.offset.min(max) };
        self.keep_visible();
    }

    /// Mark a live item finished. Its collapsed preview moves from tail to
    /// head, and its window stops following new rows.
    pub fn finish(&mut self, item: usize) {
        if let Some(entry) = self.items.get_mut(item) {
            entry.live = false;
        }
    }

    /// Apply new row budgets without changing selection or folds.
    pub fn resize(&mut self, limits: FoldLimits) {
        let before = self.cap();
        self.limits = limits;
        let cap = self.cap();
        for entry in &mut self.items {
            let follow = entry.live && entry.offset == entry.rows - entry.rows.min(before);
            let max = entry.rows - entry.rows.min(cap);
            entry.offset = if follow { max } else { entry.offset.min(max) };
        }
        self.keep_visible();
    }

    /// Select an existing item, as a pointer press on its frame would.
    pub fn select(&mut self, item: usize) {
        if item < self.items.len() {
            self.selected = item;
            self.keep_visible();
        }
    }

    /// Select an existing item and fold or unfold it.
    pub fn toggle(&mut self, item: usize) {
        if let Some(entry) = self.items.get(item) {
            let expanded = !entry.expanded;
            self.selected = item;
            self.set_expanded(item, expanded);
            self.keep_visible();
        }
    }

    /// Fold or unfold one item. A live item opens at its newest rows.
    pub fn set_expanded(&mut self, item: usize, expanded: bool) {
        let shown = self.items.get(item).map_or(0, |entry| self.shown(entry));
        if self
            .state(item)
            .is_none_or(|state| state == FoldState::Plain)
        {
            return;
        }
        let entry = &mut self.items[item];
        if entry.expanded == expanded {
            return;
        }
        entry.expanded = expanded;
        if expanded && entry.live {
            entry.offset = entry.rows - shown;
        }
        self.keep_visible();
    }

    /// Move an expanded item's window by `delta` body rows, as a wheel would.
    pub fn scroll(&mut self, item: usize, delta: isize) {
        self.scroll_item(item, delta);
    }

    /// The number of items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the list holds no item.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The host's current row budgets.
    #[must_use]
    pub fn limits(&self) -> FoldLimits {
        self.limits
    }

    /// The item the keyboard acts on, absent in an empty list.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        (!self.items.is_empty()).then_some(self.selected)
    }

    /// First list row inside the viewport.
    #[must_use]
    pub fn top(&self) -> usize {
        self.top
    }

    /// Rows the whole list would occupy, saturating.
    #[must_use]
    pub fn total_rows(&self) -> usize {
        self.start(self.items.len())
    }

    /// An item's body row count.
    #[must_use]
    pub fn rows(&self, item: usize) -> Option<usize> {
        self.items.get(item).map(|entry| entry.rows)
    }

    /// What an item's frame shows.
    #[must_use]
    pub fn state(&self, item: usize) -> Option<FoldState> {
        self.items.get(item).map(|entry| self.fold(entry))
    }

    /// The body rows an item's frame shows: its window, preview, or all of it.
    #[must_use]
    pub fn window(&self, item: usize) -> Option<Range<usize>> {
        let entry = self.items.get(item)?;
        let preview = self.preview();
        Some(match self.fold(entry) {
            FoldState::Plain => 0..entry.rows,
            FoldState::Collapsed if entry.live => entry.rows - preview..entry.rows,
            FoldState::Collapsed => 0..preview,
            FoldState::Expanded => entry.offset..entry.offset + self.shown(entry),
        })
    }

    /// The rows inside the viewport, top to bottom; at most `height` of them.
    /// A press on viewport row `n` belongs to the item named by entry `n`.
    #[must_use]
    pub fn layout(&self) -> Vec<FoldRow> {
        let mut rows = Vec::new();
        if self.limits.height == 0 {
            return rows;
        }
        let end = self.top.saturating_add(self.limits.height);
        let mut start = 0usize;
        for index in 0..self.items.len() {
            let next = start.saturating_add(self.frame(index));
            for at in start.max(self.top)..next.min(end) {
                rows.push(self.frame_row(index, at - start));
            }
            if next >= end {
                break;
            }
            start = next;
        }
        rows
    }

    /// The thumb of the whole list's scrollbar, when it exceeds the viewport.
    #[must_use]
    pub fn scrollbar(&self) -> Option<Range<usize>> {
        thumb(self.total_rows(), self.limits.height, self.top)
    }

    fn append(&mut self, rows: usize, live: bool) -> usize {
        self.items.push(Item {
            inline: None,
            rows,
            offset: 0,
            expanded: false,
            live,
        });
        self.keep_visible();
        self.items.len() - 1
    }

    /// Zero-height viewports use a one-row logical capacity for bounds.
    fn capacity(&self) -> usize {
        self.limits.height.max(1)
    }

    /// Body rows a frame may show: its window, and never more than the
    /// viewport leaves beside the header.
    fn cap(&self) -> usize {
        let beside_header = self.capacity().saturating_sub(1).max(1);
        self.limits.window.max(1).min(beside_header)
    }

    /// A preview stays shorter than a window, leaving its hint a row.
    fn preview(&self) -> usize {
        self.limits.preview.min(self.cap() - 1)
    }

    fn shown(&self, item: &Item) -> usize {
        item.rows.min(self.cap())
    }

    fn fold(&self, item: &Item) -> FoldState {
        if item.rows <= self.preview() {
            FoldState::Plain
        } else if item.expanded {
            FoldState::Expanded
        } else {
            FoldState::Collapsed
        }
    }

    /// Header plus body rows, including a collapsed item's hint.
    fn frame(&self, index: usize) -> usize {
        let item = &self.items[index];
        if let Some(height) = item.inline {
            return height;
        }
        let body = match self.fold(item) {
            FoldState::Plain => item.rows,
            FoldState::Collapsed => self.preview() + 1,
            FoldState::Expanded => self.shown(item),
        };
        body.saturating_add(1)
    }

    pub(super) fn start(&self, index: usize) -> usize {
        (0..index).fold(0usize, |sum, at| sum.saturating_add(self.frame(at)))
    }

    fn frame_row(&self, index: usize, row: usize) -> FoldRow {
        let item = &self.items[index];
        if item.inline.is_some() {
            return FoldRow::Body {
                item: index,
                line: item.offset + row,
                bar: BarCell::None,
            };
        }
        let state = self.fold(item);
        let Some(body) = row.checked_sub(1) else {
            return FoldRow::Header {
                item: index,
                selected: index == self.selected,
                state,
            };
        };
        let preview = self.preview();
        let hint = FoldRow::Hint {
            item: index,
            hidden: item.rows.saturating_sub(preview),
        };
        let plain = |line| FoldRow::Body {
            item: index,
            line,
            bar: BarCell::None,
        };
        match state {
            FoldState::Collapsed if item.live && body == 0 => hint,
            FoldState::Collapsed if item.live => plain(item.rows - preview + body - 1),
            FoldState::Collapsed if body == preview => hint,
            FoldState::Plain | FoldState::Collapsed => plain(body),
            FoldState::Expanded => FoldRow::Body {
                item: index,
                line: item.offset + body,
                bar: match thumb(item.rows, self.shown(item), item.offset) {
                    None => BarCell::None,
                    Some(range) if range.contains(&body) => BarCell::Thumb,
                    Some(_) => BarCell::Track,
                },
            },
        }
    }

    fn scroll_item(&mut self, index: usize, delta: isize) -> bool {
        let Some(item) = self.items.get(index) else {
            return false;
        };
        if self.fold(item) != FoldState::Expanded {
            return false;
        }
        let max = item.rows - self.shown(item);
        let next = item.offset.saturating_add_signed(delta).min(max);
        let moved = next != item.offset;
        self.items[index].offset = next;
        moved
    }

    fn scroll_selected(&mut self, delta: isize) -> bool {
        self.scroll_item(self.selected, delta)
    }

    fn select_bounded(&mut self, item: usize) {
        self.select(item.min(self.items.len().saturating_sub(1)));
    }

    /// Move the selection a viewport of rows, and always at least one item.
    pub(super) fn page(&mut self, forward: bool) {
        let start = self.start(self.selected);
        let target = if forward {
            start.saturating_add(self.capacity())
        } else {
            start.saturating_sub(self.capacity())
        };
        let mut end = 0usize;
        let mut item = (0..self.items.len())
            .find(|index| {
                end = end.saturating_add(self.frame(*index));
                end > target
            })
            .unwrap_or(usize::MAX);
        if item == self.selected {
            item = if forward {
                item.saturating_add(1)
            } else {
                item.saturating_sub(1)
            };
        }
        self.select_bounded(item);
    }

    fn keep_visible(&mut self) {
        let capacity = self.capacity();
        self.top = self.top.min(self.total_rows().saturating_sub(capacity));
        if self.items.is_empty() {
            return;
        }
        let start = self.start(self.selected);
        let frame = self.frame(self.selected).min(capacity);
        if start < self.top {
            self.top = start;
        } else if start.saturating_add(frame) > self.top.saturating_add(capacity) {
            self.top = start.saturating_add(frame) - capacity;
        }
    }
}

impl Component for FoldList {
    fn handle(&mut self, key: Key) -> Flow {
        let page = isize::try_from(self.cap()).unwrap_or(isize::MAX);
        match key {
            Key::Esc => return Flow::Close(false),
            Key::Up => {
                if !self.scroll_selected(-1) {
                    self.select_bounded(self.selected.saturating_sub(1));
                }
            }
            Key::Down => {
                if !self.scroll_selected(1) {
                    self.select_bounded(self.selected.saturating_add(1));
                }
            }
            Key::PageUp => {
                if !self.scroll_selected(-page) {
                    self.page(false);
                }
            }
            Key::PageDown => {
                if !self.scroll_selected(page) {
                    self.page(true);
                }
            }
            Key::Home => {
                if !self.scroll_selected(isize::MIN) {
                    self.select_bounded(0);
                }
            }
            Key::End => {
                if !self.scroll_selected(isize::MAX) {
                    self.select_bounded(usize::MAX);
                }
            }
            Key::Tab => self.select_bounded(self.selected.saturating_add(1)),
            Key::BackTab => self.select_bounded(self.selected.saturating_sub(1)),
            Key::Enter | Key::Char(' ') => self.toggle(self.selected),
            Key::Right => self.set_expanded(self.selected, true),
            Key::Left => self.set_expanded(self.selected, false),
            _ => (),
        }
        Flow::Stay
    }

    fn view(&self) -> View {
        let mut view = View::titled("Fold list");
        for (index, item) in self.items.iter().enumerate() {
            let state = self.fold(item);
            let mut row = Row::new(format!("Item {index}"), format!("{state:?}")).note(format!(
                "rows={} offset={} live={}",
                item.rows, item.offset, item.live
            ));
            row.adjustable = state != FoldState::Plain;
            row.selected = index == self.selected;
            view = view.row(row);
        }
        view.footer("arrows/page/home/end: scroll, then move; tab: item; space: fold; Esc: close")
    }

    /// The viewport's first row is state no item row shows.
    fn fingerprint(&self) -> Fingerprint {
        Fingerprint::of_view(&self.view()).and(self.top)
    }
}
