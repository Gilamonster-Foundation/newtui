//! Report source sizes to the layout, then read its actual assignments.
//! A byte in the original text survives shrinking and widening a paragraph.
use super::{Entry, Kind, Scene, Slot, STEPS};
use crate::live::text::{locate, wrap, Row};
use newtui::{
    components::accordion::Item,
    interface::runtime::{Entry as BoundEntry, Extent, Inputs},
    layout::{frame::Anchor, Rect},
};
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameSize {
    pub banner: usize,
    pub body: usize,
    pub plan: usize,
    pub editor: usize,
    pub editor_top: usize,
    pub help: usize,
    pub width: usize,
    pub cap: usize,
}

pub struct Part<'a> {
    pub rows: Vec<Row<'a>>,
    pub range: Range<usize>,
    pub open: bool,
    pub header: bool,
}

#[cfg(test)]
impl Part<'_> {
    pub fn height(&self) -> usize {
        usize::from(self.header) + self.range.len()
    }
}

fn help_rows(height: usize) -> usize {
    match height {
        0..=5 => 0,
        6..=12 => 1,
        _ => 2,
    }
}

impl Entry {
    pub(super) fn rows(&self, width: usize) -> Vec<Row<'_>> {
        let gutter = if matches!(self.kind, Kind::Job | Kind::Table) {
            10
        } else {
            5
        };
        wrap(&self.body, width.saturating_sub(gutter))
    }

    fn measure(&self, width: usize) -> BoundEntry {
        if self.kind == Kind::Table {
            return BoundEntry::Activity(self.item.clone());
        }
        let item = self
            .item
            .clone()
            .detail(&self.item.id, self.rows(width).len());
        match self.kind {
            Kind::Prompt => BoundEntry::Authored(item),
            Kind::Answer => BoundEntry::Text(item),
            _ => BoundEntry::Activity(item),
        }
    }
}

impl Scene {
    pub fn measure(&mut self) {
        let (width, height) = self.size;
        let available = height - help_rows(height);
        let draft = self.editor.text();
        let lines = wrap(&draft, width.saturating_sub(6));
        let rest = available.saturating_sub(lines.len().clamp(1, 3));
        let mut inputs = Inputs::default();
        let metrics = &mut inputs.metrics;
        let source = |slot| {
            self.def
                .child(slot)
                .unwrap()
                .control
                .source()
                .unwrap()
                .to_owned()
        };
        metrics.sizes.insert(
            "status".into(),
            Extent::rows(if rest >= 12 && width >= 45 { 5 } else { 1 }),
        );
        metrics.sizes.insert(
            source(Slot::Footer),
            Extent {
                rows: lines.len(),
                cursor: locate(&lines, self.editor.cursor_byte()),
            },
        );
        metrics.flags.insert("ready".into(), self.ready());
        // Allow the opening banner to flow until the first live window
        // fills, even on a tall terminal. Home revisits it.
        let initial =
            self.started.is_none() && (!self.ready() || (self.def.hosts() && draft.is_empty()));
        let launch_cap =
            rest.saturating_sub(5) * usize::from(self.def.policy().window_percent) / 100;
        let launch_rows = self
            .entries
            .iter()
            .filter(|e| e.item.active)
            .map(|e| e.rows(width).len())
            .sum::<usize>();
        let at_top = self.show_top || (initial && launch_rows < launch_cap);
        metrics.anchors.insert(
            self.def.bound().definition().root.id.clone(),
            if at_top {
                Anchor::Flow(0)
            } else {
                Anchor::Body(0)
            },
        );
        inputs.entries.insert(
            source(Slot::Body),
            self.entries.iter().map(|e| e.measure(width)).collect(),
        );
        if self.has_plan() {
            let done = self.progress();
            let item = Item::new("steps", "Plan", &format!("{done} of 3 done"))
                .active(done < STEPS.len())
                .detail("steps", STEPS.len());
            inputs
                .entries
                .insert("steps".into(), vec![BoundEntry::Activity(item)]);
        }
        let area = Rect {
            width: u16::try_from(width).unwrap_or(u16::MAX),
            height: u16::try_from(available).unwrap_or(u16::MAX),
            ..Rect::default()
        };
        self.ui
            .reconcile(self.def.bound().clone(), &inputs, area)
            .expect("unique fixture occurrences");
        for e in &self.entries {
            let id = &e.item.id;
            let address = self.address(id);
            if let Some(cursor) = self
                .ui
                .child_row(&address)
                .filter(|_| self.history().focused_child() == Some(id))
            {
                let visible = self.history().window(id).unwrap_or_default();
                if !visible.is_empty() && !visible.contains(&cursor) {
                    let start = if cursor < visible.start {
                        cursor
                    } else {
                        cursor.saturating_sub(visible.len() - 1)
                    };
                    self.ui.restore_row(&address, "results", start);
                }
            } else if let Some(byte) = self.anchors.get(id) {
                self.ui
                    .restore_row(&address, id, locate(&e.rows(width), *byte));
            }
        }
    }

    pub fn frame(&self) -> FrameSize {
        let region = |slot| self.def.child(slot).and_then(|n| self.ui.region(&n.id));
        let height = |slot| region(slot).map_or(0, |p| usize::from(p.region.area.height));
        let body = height(Slot::Body);
        FrameSize {
            banner: height(Slot::Header),
            body,
            plan: height(Slot::AboveInput),
            editor: height(Slot::Footer),
            editor_top: region(Slot::Footer).map_or(0, |p| p.region.rows.start),
            help: help_rows(self.size.1),
            width: self.size.0,
            cap: self.def.policy().detail_rows(body),
        }
    }

    pub fn part<'a>(&self, e: &'a Entry, frame: &FrameSize) -> Part<'a> {
        let id = &e.item.id;
        let window = self
            .history()
            .entry_window(id)
            .expect("measured occurrence");
        Part {
            rows: e.rows(frame.width),
            range: window.rows,
            open: self.history().reading(id).is_some_and(|r| r.expanded),
            header: window.header,
        }
    }
}
