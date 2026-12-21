//! A host supplies measurements, flags and occurrence metadata. The runtime
//! owns focus and the interaction state of each compatible instance.
//! Hosts route interrupts first. An open `super::dialog::Dialog` owns dispatch.
//! Apply the single returned intent once. There is no pending event queue.

mod arrange;
mod focus;
mod inspect;
mod route;

pub use inspect::{Capability, Notice, Placement, Snapshot};
pub use route::{Effect, Intent};

use super::{Address, Bound, Control, Node};
use crate::{
    components::accordion::{Accordion, AccordionSpec, DuplicateId, Item, Presentation},
    layout::{frame::Anchor, Rect},
};
use std::collections::BTreeMap;

/// One occurrence. The instance's policy supplies the preview limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// Work with a named summary and optional retained detail.
    Activity(Item),
    /// An authored landmark using the configured preview.
    Authored(Item),
    /// Full text without a summary or preview limit.
    Text(Item),
}

/// Host measurements after wrapping.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    /// Requested height. For an accessory this is an optional upper bound.
    pub rows: usize,
    /// Cursor row for an editor.
    pub cursor: usize,
}

impl Extent {
    /// Content with no cursor offset.
    #[must_use]
    pub fn rows(rows: usize) -> Self {
        Self { rows, cursor: 0 }
    }
}

/// Inputs that determine geometry and availability.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Metrics {
    /// Readiness and visibility by source. Missing flags are false.
    pub flags: BTreeMap<String, bool>,
    /// Measurements by source. An unmeasured editor still gets a row.
    pub sizes: BTreeMap<String, Extent>,
    /// Scroll policy by frame ID. Defaults to following the tail.
    pub anchors: BTreeMap<String, Anchor>,
}

/// A complete update. No draft or retained body crosses this boundary.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Inputs {
    /// Measurements and flags for the current viewport.
    pub metrics: Metrics,
    /// In display order by source. Missing lists are empty.
    pub entries: BTreeMap<String, Vec<Entry>>,
}

/// Instance-local state. Cloning produces an independent interaction.
#[derive(Debug, Clone)]
pub struct Runtime {
    layout: Bound,
    fallback: String,
    trail: Vec<String>,
    lists: BTreeMap<String, Accordion>,
    children: BTreeMap<Address, usize>,
    area: Rect,
    metrics: Metrics,
    placements: Vec<Placement>,
}

impl Runtime {
    /// Bind an initial keyboard destination. Supply the first measurements
    /// with [`refresh`](Self::refresh) before displaying the interface.
    #[must_use]
    pub fn new(layout: Bound, fallback: &str) -> Self {
        let mut app = Self {
            layout: layout.clone(),
            fallback: fallback.into(),
            trail: Vec::new(),
            lists: BTreeMap::new(),
            children: BTreeMap::new(),
            area: Rect::default(),
            metrics: Metrics::default(),
            placements: Vec::new(),
        };
        // The initial snapshot has no occurrences and cannot contain duplicates.
        if app
            .reconcile(layout, &Inputs::default(), Rect::default())
            .is_err()
        {
            unreachable!("empty occurrence lists")
        }
        app
    }

    /// Full viewport in absolute terminal coordinates.
    #[must_use]
    pub fn viewport(&self) -> Rect {
        self.area.normalized()
    }

    /// Inspect the bound description.
    #[must_use]
    pub fn layout(&self) -> &Bound {
        &self.layout
    }

    /// Inspect the independent list behind one instance ID.
    #[must_use]
    pub fn list(&self, id: &str) -> Option<&Accordion> {
        self.lists.get(id)
    }

    /// Map an existing reading position to its new wrapped row after refresh.
    pub fn restore_row(&mut self, address: &Address, source: &str, row: usize) -> bool {
        let Some(id) = address.occurrence.as_deref() else {
            return false;
        };
        self.lists
            .get_mut(&address.node)
            .is_some_and(|a| a.restore_row(id, source, row))
    }

    /// Project a new viewport with unchanged line measurements.
    pub fn resize(&mut self, area: Rect) {
        self.area = area;
        self.arrange();
    }

    /// Apply a new snapshot to the current layout.
    ///
    /// # Errors
    /// Duplicate occurrence IDs leave every instance and measurement intact.
    pub fn refresh(&mut self, inputs: &Inputs, area: Rect) -> Result<(), DuplicateId> {
        self.reconcile(self.layout.clone(), inputs, area)
    }

    /// Install a validated layout and data atomically. Changing type or source
    /// resets an instance even if another node used to occupy the same slot.
    ///
    /// # Errors
    /// A repeated ID in a list rejects the entire update.
    pub fn reconcile(
        &mut self,
        layout: Bound,
        inputs: &Inputs,
        area: Rect,
    ) -> Result<(), DuplicateId> {
        let same = |node: &Node| {
            self.layout.node(&node.id).is_some_and(|old| {
                std::mem::discriminant(&node.control) == std::mem::discriminant(&old.control)
                    && node.control.source() == old.control.source()
            })
        };
        let mut lists = BTreeMap::new();
        for node in layout.nodes() {
            if let Control::Accordion { source, policy } = &node.control {
                let mut list = match self.lists.get(&node.id).filter(|_| same(node)) {
                    Some(old) => old.clone(),
                    None => Accordion::new(AccordionSpec::new(0, 0), [])?,
                };
                let preview_rows = policy.preview_rows;
                list.refresh_entries(inputs.entries.get(source).into_iter().flatten().map(
                    |item| match item {
                        Entry::Activity(i) => (i.clone(), Presentation::Activity),
                        Entry::Authored(i) => (i.clone(), Presentation::Authored { preview_rows }),
                        Entry::Text(i) => (i.clone(), Presentation::Authored { preview_rows: 0 }),
                    },
                ))?;
                lists.insert(node.id.clone(), list);
            }
        }
        self.trail.retain(|id| layout.node(id).is_some_and(same));
        self.children.retain(|address, row| {
            if !layout.node(&address.node).is_some_and(same) {
                return false;
            }
            if let (Some((old, _)), Some((source, rows))) =
                (child(&self.lists, address), child(&lists, address))
            {
                if old == source {
                    *row = (*row).min(rows - 1);
                    return true;
                }
            }
            false
        });
        self.layout = layout;
        self.lists = lists;
        self.metrics = inputs.metrics.clone();
        self.resize(area);
        Ok(())
    }

    pub(super) fn child_source(&self, address: &Address) -> Option<&str> {
        child(&self.lists, address).map(|(source, _)| source)
    }

    /// Record the host's cursor in an interactive detail. A different table
    /// at the same index never inherits it.
    pub fn remember(&mut self, address: &Address, row: usize) -> bool {
        let Some((_, rows)) = child(&self.lists, address) else {
            return false;
        };
        self.children.insert(address.clone(), row.min(rows - 1));
        true
    }

    /// A saved host cursor, if the table is still retained.
    #[must_use]
    pub fn child_row(&self, address: &Address) -> Option<usize> {
        self.children.get(address).copied()
    }
}

fn child<'a>(
    lists: &'a BTreeMap<String, Accordion>,
    address: &Address,
) -> Option<(&'a str, usize)> {
    let id = address.occurrence.as_ref()?;
    let detail = lists
        .get(&address.node)?
        .items()
        .iter()
        .find(|item| item.id == *id)?
        .detail
        .as_ref()?;
    (detail.interactive && detail.rows > 0).then_some((&detail.source, detail.rows))
}
