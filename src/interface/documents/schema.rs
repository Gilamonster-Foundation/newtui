//! Decode into a closed struct before selecting a variant. Flattening a
//! generic map here could discard duplicate fields and their locations.
use crate::interface::{Control, Definition, Invalid, Node, Pin, Policy, Role, Slot};
use serde::{Deserialize, Deserializer};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    version: u32,
    root: Description,
}

impl Document {
    pub(super) fn into_definition(self) -> Result<Definition, Invalid> {
        Ok(Definition {
            version: self.version,
            root: self.root.node("root")?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Frame,
    Status,
    Accordion,
    Input,
    Host,
}

// Absence selects the default. Explicit null never bypasses field checks.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Description {
    id: String,
    kind: Kind,
    #[serde(default)]
    role: Role,
    #[serde(default, deserialize_with = "present")]
    label: Option<String>,
    #[serde(default, deserialize_with = "present")]
    slot: Option<Slot>,
    #[serde(default, deserialize_with = "present")]
    visible: Option<String>,
    #[serde(default, deserialize_with = "present")]
    dialog: Option<Box<crate::interface::dialog::Spec>>,
    #[serde(default, deserialize_with = "present")]
    source: Option<String>,
    #[serde(default, deserialize_with = "present")]
    children: Option<Vec<Description>>,
    #[serde(default, deserialize_with = "present")]
    pin: Option<Pin>,
    #[serde(default, deserialize_with = "present")]
    max_rows: Option<u16>,
    #[serde(default, deserialize_with = "present")]
    enabled: Option<String>,
    #[serde(default, deserialize_with = "present")]
    window_percent: Option<u8>,
    #[serde(default, deserialize_with = "present")]
    preview_rows: Option<u16>,
    #[serde(default, deserialize_with = "present")]
    hide_when_empty: Option<bool>,
}

impl Description {
    fn node(self, path: &str) -> Result<Node, Invalid> {
        let error = |field: &str, reason: &str| Invalid {
            path: format!("{path}.{field}"),
            reason: reason.into(),
        };
        let only = |kind, field: &str, supplied: bool| {
            if supplied && self.kind != kind {
                return Err(error(field, &format!("only valid for {kind:?}")));
            }
            Ok(())
        };
        only(Kind::Frame, "children", self.children.is_some())?;
        only(Kind::Status, "pin", self.pin.is_some())?;
        only(Kind::Input, "enabled", self.enabled.is_some())?;
        only(Kind::Input, "max_rows", self.max_rows.is_some())?;
        only(
            Kind::Accordion,
            "window_percent",
            self.window_percent.is_some(),
        )?;
        only(Kind::Accordion, "preview_rows", self.preview_rows.is_some())?;
        only(
            Kind::Accordion,
            "hide_when_empty",
            self.hide_when_empty.is_some(),
        )?;
        if self.kind == Kind::Frame && self.source.is_some() {
            return Err(error("source", "frames have no source"));
        }
        let source = || self.source.ok_or_else(|| error("source", "missing source"));
        let control = match self.kind {
            Kind::Frame => {
                let children = self
                    .children
                    .ok_or_else(|| error("children", "missing children"))?;
                let nodes = children
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| n.node(&format!("{path}.children[{i}]")))
                    .collect::<Result<_, _>>()?;
                Control::Frame(nodes)
            }
            Kind::Status => Control::Status {
                source: source()?,
                pin: self.pin.unwrap_or_default(),
            },
            Kind::Accordion => {
                let defaults = Policy::default();
                let policy = Policy {
                    window_percent: self.window_percent.unwrap_or(defaults.window_percent),
                    preview_rows: self.preview_rows.unwrap_or(defaults.preview_rows),
                    hide_when_empty: self.hide_when_empty.unwrap_or(defaults.hide_when_empty),
                };
                Control::Accordion {
                    source: source()?,
                    policy,
                }
            }
            Kind::Input => Control::Input {
                source: source()?,
                max_rows: self.max_rows.unwrap_or(1),
                enabled: self.enabled,
            },
            Kind::Host => Control::Host { source: source()? },
        };
        Ok(Node {
            id: self.id,
            control,
            slot: self.slot,
            role: self.role,
            label: self.label,
            visible: self.visible,
            dialog: self.dialog,
        })
    }
}
