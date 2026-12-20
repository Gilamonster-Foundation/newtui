//! Independently folding live summaries. Hosts retain, wrap and draw the
//! detail rows. Only stable occurrence IDs carry reader choices through refresh.
mod command;
mod input;
mod render;
mod spec;
mod window;
pub use window::{Disclosure, EntryWindow, Presentation};

use super::fold_list::{FoldLimits, FoldList, FoldRow, FoldState};
pub use command::Command;
pub use input::Action;
pub use spec::{AccordionSpec, Detail, DuplicateId, Item, OnFinish, Reading};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

/// Ordered metadata and reading positions. No body content or clock.
#[derive(Debug, Clone)]
pub struct Accordion {
    spec: AccordionSpec,
    items: Vec<Item>,
    readings: Vec<Reading>,
    presentations: Vec<Presentation>,
    selected: Option<usize>,
    following: bool,
    child: bool,
    top: usize,
}

impl Accordion {
    /// Seed an accordion. The initial header is the newest active item
    /// (otherwise the last item) in follow mode, or the first in browse mode.
    ///
    /// # Errors
    /// Returns the first duplicate occurrence ID.
    pub fn new(
        spec: AccordionSpec,
        items: impl IntoIterator<Item = Item>,
    ) -> Result<Self, DuplicateId> {
        let mut list = Self {
            spec,
            items: vec![],
            readings: vec![],
            presentations: vec![],
            selected: None,
            following: spec.follow_latest,
            child: false,
            top: 0,
        };
        list.refresh(items)?;
        Ok(list)
    }

    /// Replace the host snapshot in caller order. A new activity never moves
    /// existing keyboard focus. Removing the selection prefers a surviving
    /// successor, then a predecessor. A full replacement clears focus.
    ///
    /// # Errors
    /// Duplicate IDs leave the previous snapshot and all reader state intact.
    pub fn refresh(&mut self, items: impl IntoIterator<Item = Item>) -> Result<(), DuplicateId> {
        self.refresh_entries(items.into_iter().map(|item| (item, Presentation::Activity)))
    }

    /// Replace the snapshot, mixing authored entries and live summaries.
    /// The host supplies row counts after wrapping for the current width.
    ///
    /// # Errors
    /// Repeated occurrence IDs leave the previous snapshot intact.
    pub fn refresh_entries(
        &mut self,
        entries: impl IntoIterator<Item = (Item, Presentation)>,
    ) -> Result<(), DuplicateId> {
        let (items, presentations): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
        let mut ids = BTreeSet::new();
        for item in &items {
            if !ids.insert(&item.id) {
                return Err(DuplicateId(item.id.clone()));
            }
        }
        let anchor = self.anchor_row();
        let old: BTreeMap<_, _> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| (&item.id, i))
            .collect();
        let readings = items
            .iter()
            .zip(&presentations)
            .map(|(item, presentation)| {
                let prior = old
                    .get(&item.id)
                    .filter(|&&i| {
                        std::mem::discriminant(&self.presentations[i])
                            == std::mem::discriminant(presentation)
                    })
                    .map(|&i| (&self.items[i], self.readings[i]));
                Reading::update(self.spec, prior, item)
            })
            .collect();
        let initial = self.items.is_empty();
        let selected = self.selected.and_then(|i| {
            self.items[i..]
                .iter()
                .chain(self.items[..i].iter().rev())
                .find(|it| ids.contains(&it.id))
                .and_then(|it| items.iter().position(|new| new.id == it.id))
        });
        if self.child {
            self.child = self.selected.zip(selected).is_some_and(|(a, b)| {
                let old = &self.items[a];
                let new = &items[b];
                old.id == new.id && old.source() == new.source()
            });
        }
        self.presentations = presentations;
        self.items = items;
        self.readings = readings;
        self.selected = if initial && !self.items.is_empty() {
            Some(if self.following { self.latest() } else { 0 })
        } else {
            selected
        };
        self.reflow(anchor);
        Ok(())
    }

    /// Resize the list and per-body limit in host-wrapped rows.
    pub fn resize(&mut self, height: usize, window: usize) {
        if (height, window) == (self.spec.height, self.spec.window) {
            return;
        }
        let row = self.anchor_row();
        self.spec.height = height;
        self.spec.window = window;
        self.reflow(row);
    }

    /// Items in display order, indexed by the rows of [`Self::layout`].
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Keyboard target, independent of the activity in view.
    #[must_use]
    pub fn selected_id(&self) -> Option<&str> {
        self.selected.map(|i| self.items[i].id.as_str())
    }

    /// Whether the outer viewport tracks the latest activity.
    #[must_use]
    pub fn following(&self) -> bool {
        self.following
    }

    /// Occurrence receiving child input, if any.
    #[must_use]
    pub fn focused_child(&self) -> Option<&str> {
        self.selected_id().filter(|_| self.child)
    }

    /// Reader intent for one occurrence, including when its body is hidden.
    #[must_use]
    pub fn reading(&self, id: &str) -> Option<Reading> {
        self.index(id).map(|i| self.readings[i])
    }

    /// Bounded body range before outer clipping. Empty when folded.
    /// None means the occurrence or its detail is unavailable.
    #[must_use]
    pub fn window(&self, id: &str) -> Option<Range<usize>> {
        let projection = self.entry_window(id)?;
        projection.total.map(|_| projection.rows)
    }

    /// First visible row in the list.
    #[must_use]
    pub fn top(&self) -> usize {
        self.top
    }

    /// Combined row count, including one header per activity.
    #[must_use]
    pub fn total_rows(&self) -> usize {
        self.geometry().total_rows()
    }

    /// Visible headers and source row indices. No extra hint rows.
    #[must_use]
    pub fn layout(&self) -> Vec<FoldRow> {
        let mut rows = self.geometry().layout();
        for row in &mut rows {
            if let FoldRow::Header {
                item,
                selected,
                state,
            } = row
            {
                *selected = self.selected == Some(*item);
                *state = if self.items[*item].rows() == 0 {
                    FoldState::Plain
                } else if self.readings[*item].expanded {
                    FoldState::Expanded
                } else {
                    FoldState::Collapsed
                };
            }
        }
        rows
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.items.iter().position(|it| it.id == id)
    }

    fn latest(&self) -> usize {
        self.items
            .iter()
            .rposition(|it| it.active)
            .unwrap_or(self.items.len().saturating_sub(1))
    }

    fn geometry(&self) -> FoldList {
        let limits = FoldLimits {
            height: self.spec.height,
            window: self.spec.window,
            preview: 0,
        };
        let windows = self.items.iter().enumerate().map(|(i, item)| {
            let view = self.project(i);
            if self.presentations[i].inline(item) {
                (item.rows(), view.rows.start, Some(view.rows.len()))
            } else if view.rows.is_empty() {
                (0, 0, None)
            } else {
                (item.rows(), view.rows.start, None)
            }
        });
        FoldList::from_windows(limits, windows, self.selected.unwrap_or(0), self.top)
    }

    fn anchor_row(&self) -> Option<usize> {
        if self.following {
            return None;
        }
        self.geometry().start(self.selected?).checked_sub(self.top)
    }

    fn can_enter(&self, i: usize) -> bool {
        self.readings[i].expanded
            && self.spec.cap() > 0
            && self.items[i]
                .detail
                .as_ref()
                .is_some_and(|d| d.interactive && d.rows > 0)
    }

    fn reflow(&mut self, row: Option<usize>) {
        for i in 0..self.items.len() {
            let cap = self.capacity(i);
            self.readings[i].clamp(&self.items[i], cap);
        }
        self.child &= self.selected.is_some_and(|i| self.can_enter(i));
        let mut list = self.geometry();
        if self.following {
            list.select(self.latest());
        } else {
            list.anchor(row);
        }
        self.top = list.top();
    }
}
