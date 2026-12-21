use super::super::{Control, Effect, Node, Runtime};
use crate::{layout::frame::Anchor, Component, Fingerprint, Flow, Key, Row, View};

// Preserve the ordered structure and every policy, including invisible nodes.
// Host-retained data belongs in the enclosing host component's fingerprint.
fn node_id(n: &Node) -> Fingerprint {
    let f = Fingerprint::of(&n.id)
        .and(n.children().len())
        .and(n.slot.is_some())
        .and(n.slot.map_or(0, |slot| slot as u8))
        .and(n.role as u8)
        .and(n.label.is_some())
        .and(n.label.as_deref().unwrap_or_default())
        .and(n.visible.is_some())
        .and(n.visible.as_deref().unwrap_or_default());
    let f = match &n.dialog {
        Some(spec) => spec.fingerprint(f.and(true)),
        None => f.and(false),
    };
    match &n.control {
        Control::Frame(_) => f.and("frame"),
        Control::Status { source, pin } => f.and("status").and(source).and(*pin as u8),
        Control::Host { source } => f.and("host").and(source),
        Control::Input {
            source,
            enabled,
            max_rows,
        } => f
            .and("input")
            .and(source)
            .and(enabled.is_some())
            .and(enabled.as_deref().unwrap_or_default())
            .and(max_rows),
        Control::Accordion { source, policy: p } => f
            .and("list")
            .and(source)
            .and(p.window_percent)
            .and(p.preview_rows)
            .and(p.hide_when_empty),
    }
}

impl Component for Runtime {
    fn handle(&mut self, key: Key) -> Flow {
        if self.dispatch(key).effect == Effect::Leave {
            Flow::Close(false)
        } else {
            Flow::Stay
        }
    }

    fn view(&self) -> View {
        let mut view = View::titled(&self.layout.definition().root.id);
        for place in &self.placements {
            let rows = &place.region.rows;
            let mut row = Row::new(&place.label, format!("{}..{}", rows.start, rows.end));
            row.selected = self.focused() == Some(place.address.node.as_str());
            if !place.enabled {
                row = row.note("Disabled");
            }
            view = view.row(row);
        }
        view.footer("Esc returns")
    }

    fn fingerprint(&self) -> Fingerprint {
        let mut children = Vec::new();
        for node in self.layout.nodes() {
            children.push(node_id(node));
            if let Some(list) = self.list(&node.id) {
                children.push(list.fingerprint());
            }
        }
        let mut result = Fingerprint::compound(self.view(), children)
            .and(self.area.x)
            .and(self.area.y)
            .and(self.area.width)
            .and(self.area.height)
            .and(&self.fallback)
            .and(self.trail.len());
        for id in &self.trail {
            result = result.and(id);
        }
        result = result.and(self.metrics.flags.len());
        for (flag, value) in &self.metrics.flags {
            result = result.and(flag).and(value);
        }
        result = result.and(self.metrics.sizes.len());
        for (source, extent) in &self.metrics.sizes {
            result = result.and(source).and(extent.rows).and(extent.cursor);
        }
        result = result.and(self.metrics.anchors.len());
        for (frame, anchor) in &self.metrics.anchors {
            result = match anchor {
                Anchor::Flow(n) => result.and(frame).and("flow").and(n),
                Anchor::Body(n) => result.and(frame).and("body").and(n),
                Anchor::Tail => result.and(frame).and("tail"),
            };
        }
        for (address, row) in &self.children {
            result = result
                .and(&address.node)
                .and(address.occurrence.as_deref().unwrap_or_default())
                .and(row);
        }
        result
    }
}
