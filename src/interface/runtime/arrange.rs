//! Convert named, measured sources to the same rectangles used for clicks.
use super::{Accordion, Control, Extent, Metrics, Node, Placement, Runtime};
use crate::{
    interface::{Pin, Slot},
    layout::{
        frame::{Anchor, Editor, Frame, Region},
        Rect,
    },
};
use std::collections::BTreeMap;

impl Runtime {
    pub(super) fn arrange(&mut self) {
        self.placements.clear();
        let mut plan = Plan {
            lists: &mut self.lists,
            metrics: &self.metrics,
            places: &mut self.placements,
        };
        let root = &self.layout.definition().root;
        if plan.visible(root) {
            let count = plan.requested(root);
            let body = Frame {
                body: Some(count),
                ..Frame::default()
            }
            .project(self.area, Anchor::Tail)
            .body;
            plan.place(root, body, false);
        }
        self.repair_focus();
    }
}

struct Plan<'a> {
    lists: &'a mut BTreeMap<String, Accordion>,
    metrics: &'a Metrics,
    places: &'a mut Vec<Placement>,
}

impl Plan<'_> {
    fn permits(&self, flag: Option<&str>) -> bool {
        flag.is_none_or(|name| self.metrics.flags.get(name) == Some(&true))
    }

    fn visible(&self, node: &Node) -> bool {
        self.permits(node.visible.as_deref())
            && match node.control {
                Control::Accordion { policy, .. } if policy.hide_when_empty => {
                    !self.lists[&node.id].items().is_empty()
                }
                _ => true,
            }
    }

    fn size(&self, node: &Node) -> Option<Extent> {
        self.metrics.sizes.get(node.control.source()?).copied()
    }

    fn requested(&self, node: &Node) -> usize {
        match node.control {
            Control::Accordion { .. } => self.lists[&node.id].natural_rows(),
            Control::Frame(_) => node
                .children()
                .iter()
                .filter(|n| self.visible(n))
                .fold(0usize, |sum, n| sum.saturating_add(self.requested(n))),
            _ => self.size(node).map_or(1, |s| s.rows.max(1)),
        }
    }

    fn frame(&self, node: &Node, area: Rect) -> Frame {
        let child = |slot| node.child(slot).filter(|n| self.visible(n));
        let header = child(Slot::Header);
        let pin = match header.map(|n| &n.control) {
            Some(Control::Status { pin, .. }) => *pin,
            _ => Pin::OnReach,
        };
        let editor = child(Slot::Footer).map(|n| {
            let size = self.size(n).unwrap_or_default();
            let max_rows = match n.control {
                Control::Input { max_rows, .. } => max_rows,
                _ => u16::MAX,
            };
            Editor {
                rows: size.rows.max(1),
                cursor: size.cursor,
                max_rows,
            }
        });
        let accessory = child(Slot::AboveInput).map_or(0, |n| {
            let wanted = self.requested(n);
            let cap = match n.control {
                Control::Accordion { policy, .. } => {
                    let budget = policy.detail_rows(area.height.into()).saturating_add(1);
                    self.size(n).map_or(budget, |s| s.rows.min(budget))
                }
                _ => wanted,
            };
            wanted.min(cap)
        });
        Frame {
            banner: header.map_or(0, |n| self.requested(n)),
            pin,
            editor,
            accessory,
            body: child(Slot::Body).map(|n| self.requested(n)),
        }
    }

    fn place(&mut self, node: &Node, mut region: Region, compact: bool) {
        let mut enabled = true;
        match &node.control {
            Control::Frame(children) => {
                let anchor = self
                    .metrics
                    .anchors
                    .get(&node.id)
                    .copied()
                    .unwrap_or_default();
                let projection = self.frame(node, region.area).project(region.area, anchor);
                for child in children {
                    if let Some(slot) = child.slot.filter(|_| self.visible(child)) {
                        self.place(
                            child,
                            projection.region(slot).clone(),
                            slot == Slot::Header && projection.compact,
                        );
                    }
                }
                return;
            }
            Control::Input { enabled: flag, .. } => enabled = self.permits(flag.as_deref()),
            Control::Accordion { policy, .. } => {
                let height = usize::from(region.area.height);
                let window = if node.slot == Some(Slot::AboveInput) {
                    height.saturating_sub(1)
                } else {
                    policy.detail_rows(height)
                };
                let Some(list) = self.lists.get_mut(&node.id) else {
                    return;
                };
                list.resize(height, window);
                region.rows = list.top()..list.top().saturating_add(list.layout().len());
            }
            _ => {}
        }
        self.places.push(Placement {
            address: node.address(),
            label: node.label.clone().unwrap_or_else(|| node.id.clone()),
            role: node.role,
            region,
            compact,
            enabled,
        });
    }
}
