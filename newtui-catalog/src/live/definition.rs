//! The two fixture hosts share the public adapter. This layer only checks
//! the combinations that the offline story can actually supply.
#[path = "../../../examples/support/live_layouts.rs"]
mod layouts;
mod runbook;
pub(super) use newtui::interface::Pin;
use newtui::interface::{
    documents::{read, Format},
    Bound, Control, Node, Policy, Slot,
};

/// A validated, versioned layout supported by the local catalog host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition(Bound);

impl Definition {
    pub fn session() -> Self {
        Self(
            layouts::session()
                .bind(&layouts::bindings())
                .expect("session fixture"),
        )
    }

    pub fn deployment() -> Self {
        Self(
            layouts::deployment()
                .bind(&layouts::bindings())
                .expect("deployment fixture"),
        )
    }

    pub fn bound(&self) -> &Bound {
        &self.0
    }

    pub(super) fn child(&self, slot: Slot) -> Option<&Node> {
        self.0.definition().root.child(slot)
    }

    pub(super) fn id(&self, slot: Slot) -> &str {
        &self.child(slot).expect("validated session slot").id
    }

    pub(super) fn hosts(&self) -> bool {
        self.child(Slot::Body).and_then(|n| n.control.source()) == Some("hosts")
    }

    pub(super) fn policy(&self) -> Policy {
        match self.child(Slot::Body).map(|n| &n.control) {
            Some(Control::Accordion { policy, .. }) => *policy,
            _ => unreachable!("validated body"),
        }
    }

    pub(super) fn pin(&self) -> Pin {
        match self.child(Slot::Header).map(|n| &n.control) {
            Some(Control::Status { pin, .. }) => *pin,
            _ => unreachable!("validated banner"),
        }
    }

    pub(super) fn tune(&mut self, slot: Slot, change: impl FnOnce(&mut Control)) {
        let mut def = self.0.definition().clone();
        if let Control::Frame(children) = &mut def.root.control {
            if let Some(node) = children.iter_mut().find(|n| n.slot == Some(slot)) {
                change(&mut node.control);
            }
        }
        self.0
            .replace(def, &layouts::bindings())
            .expect("local controls select valid policies");
    }

    // The guide has nine rows available at the recording size. Show the
    // current bindings and editable properties without truncating a document.
    pub(super) fn outline(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for slot in [Slot::Header, Slot::Body, Slot::AboveInput, Slot::Footer] {
            if let Some(node) = self.child(slot) {
                lines.push(format!(
                    "{}   {}",
                    node.id,
                    node.control.source().unwrap_or_default()
                ));
                match node.control {
                    Control::Status { pin, .. } => lines.push(format!(
                        "  pin: {}",
                        if pin == Pin::Scroll {
                            "scroll"
                        } else {
                            "on_reach"
                        }
                    )),
                    Control::Accordion { policy, .. } if slot == Slot::Body => {
                        lines.push(format!("  window_percent: {}", policy.window_percent));
                        lines.push(format!("  preview_rows: {}", policy.preview_rows));
                    }
                    _ => {}
                }
            }
        }
        lines
    }

    pub(super) fn parse(text: &str, yaml: bool) -> Result<Self, String> {
        let format = if yaml { Format::Yaml } else { Format::Json };
        Self::accept(read(text, format, &layouts::bindings()).map_err(|e| e.to_string())?)
    }

    fn accept(bound: Bound) -> Result<Self, String> {
        let layout = Self(bound);
        let source = |slot| layout.child(slot).and_then(|n| n.control.source());
        if source(Slot::Header) != Some("status")
            || !matches!(source(Slot::Body), Some("events" | "hosts"))
        {
            return Err("expected a status header and an events or hosts body".into());
        }
        let editor = if layout.hosts() { "filter" } else { "draft" };
        if source(Slot::Footer) != Some(editor) {
            return Err(format!("expected a {editor} footer for this feed"));
        }
        if let Some(node) = layout.child(Slot::AboveInput) {
            if layout.hosts() || node.control.source() != Some("steps") {
                return Err("above_input needs a steps source in the session".into());
            }
        }
        Ok(layout)
    }

    pub fn read(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path} {e}"))?;
        Self::parse(&text, path.ends_with(".yaml") || path.ends_with(".yml"))
            .map_err(|e| format!("{path} {e}"))
    }
}
