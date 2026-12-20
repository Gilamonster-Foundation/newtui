//! The headless view and optional terminal adapter share one assignment.
mod fingerprint;
use super::{Address, Control, Runtime};
use crate::{components::fold_list::FoldRow, interface::Role, layout::frame::Region};

/// One visible leaf. A zero-height assignment cannot receive pointer events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// Instance being displayed.
    pub address: Address,
    /// Text alternative supplied by the definition, defaulting to its ID.
    pub label: String,
    /// Host palette key.
    pub role: Role,
    /// Current rectangle and visible source range.
    pub region: Region,
    /// Header is displaying its one-line variant.
    pub compact: bool,
    /// The readiness condition permits edits.
    pub enabled: bool,
}

/// Actions available at the current keyboard destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// Unwind one level or return to the host.
    Back,
    /// Edit the current draft.
    Edit,
    /// Offer the current draft to the host.
    Submit,
    /// Navigate a nonempty list.
    Browse,
    /// Change the selected occurrence's expansion.
    Toggle,
    /// Resume following the latest entry.
    Follow,
    /// Enter the selected open interactive detail.
    EnterChild,
    /// Forward input to a custom control or entered child.
    Forward,
}

/// Conditions visible to the host independently of theme and glyphs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// Waiting on the editor's readiness flag.
    Disabled(Address),
    /// A visible summary has no retained body.
    Unavailable(Address),
}

/// Comparable observation of a screen, including source rows after clipping.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// Visible controls in declaration order.
    pub regions: Vec<Placement>,
    /// Visible list rows by instance, including source row indices.
    pub rows: std::collections::BTreeMap<String, Vec<FoldRow>>,
    /// The current path from root to recipient.
    pub focus: Vec<Address>,
    /// Available interactions at the current recipient.
    pub actions: Vec<Capability>,
    /// Host-readable conditions.
    pub notices: Vec<Notice>,
}

impl Runtime {
    /// Look up a visible instance, including its absolute origin.
    #[must_use]
    pub fn region(&self, id: &str) -> Option<&Placement> {
        self.placements.iter().find(|r| r.address.node == id)
    }

    /// Inspect without draining events or moving focus.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        let mut result = Snapshot {
            regions: self.placements.clone(),
            focus: self.focus_path(),
            actions: self.actions(),
            ..Snapshot::default()
        };
        for p in &result.regions {
            if !p.enabled {
                result.notices.push(Notice::Disabled(p.address.clone()));
            }
            if let Some(list) = self.list(&p.address.node) {
                let rows = list.layout();
                for row in &rows {
                    if let FoldRow::Header { item, .. } = *row {
                        let entry = &list.items()[item];
                        if entry.detail.is_none() {
                            result
                                .notices
                                .push(Notice::Unavailable(p.address.clone().occurrence(&entry.id)));
                        }
                    }
                }
                result.rows.insert(p.address.node.clone(), rows);
            }
        }
        result
    }

    fn actions(&self) -> Vec<Capability> {
        use Capability::{Back, Browse, Edit, EnterChild, Follow, Forward, Submit, Toggle};
        let mut actions = vec![Back];
        let Some(id) = self.focused() else {
            return actions;
        };
        if let Some(list) = self.list(id) {
            if list.focused_child().is_some() {
                actions.push(Forward);
            } else if !list.items().is_empty() {
                actions.extend([Browse, Follow]);
                if let Some(item) = list.selected_id() {
                    if list.can_toggle(item) {
                        actions.push(Toggle);
                    }
                    if list.can_focus_child(item) {
                        actions.push(EnterChild);
                    }
                }
            }
        } else if self.region(id).is_some_and(|r| r.enabled) {
            match self.layout.node(id).map(|n| &n.control) {
                Some(Control::Input { .. }) => actions.extend([Edit, Submit]),
                Some(Control::Host { .. }) => actions.push(Forward),
                _ => {}
            }
        }
        actions
    }

    /// Give each renderer its assigned area and semantic role. Supply a host
    /// editor, table or ASCII-only presentation through the same callback.
    /// Call [`refresh`](Self::refresh) first if the wrap width changed.
    #[cfg(feature = "ratatui")]
    pub fn draw(
        &mut self,
        frame: &mut ratatui::Frame<'_>,
        area: ratatui::layout::Rect,
        mut paint: impl FnMut(
            &mut ratatui::Frame<'_>,
            ratatui::layout::Rect,
            &Placement,
            Option<&super::Accordion>,
        ),
    ) {
        let area = area.intersection(frame.area());
        self.resize(crate::layout::Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: area.height,
        });
        for p in &self.placements {
            let r = p.region.area;
            if r.width > 0 && r.height > 0 {
                paint(
                    frame,
                    ratatui::layout::Rect::new(r.x, r.y, r.width, r.height),
                    p,
                    self.list(&p.address.node),
                );
            }
        }
    }
}
