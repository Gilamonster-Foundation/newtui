//! A small closed vocabulary for these two scenes. The host binds every slot.
//! No callbacks, commands, retained output or draft text enter a definition.
use content_addressable::{canonical, ContentAddressable, ContentError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Pin {
    OnReach,
    Scroll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Feed {
    Events,
    Hosts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Input {
    Draft,
    Filter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Accessory {
    Steps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct History {
    pub source: Feed,
    pub window_percent: u8,
    /// Zero shows all text.
    pub preview_rows: u8,
}

/// A versioned frame with a status banner, history, optional accessory and editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    version: u8,
    pub(super) banner: Pin,
    pub(super) history: History,
    pub(super) above_input: Option<Accessory>,
    pub(super) input: Input,
}

impl ContentAddressable for Definition {
    fn canonical_form(&self) -> Result<Vec<u8>, ContentError> {
        canonical::to_canonical_dagcbor(self)
    }
}

impl Definition {
    pub fn session() -> Self {
        Self {
            version: 1,
            banner: Pin::OnReach,
            history: History {
                source: Feed::Events,
                window_percent: 40,
                preview_rows: 3,
            },
            above_input: Some(Accessory::Steps),
            input: Input::Draft,
        }
    }

    pub fn deployment() -> Self {
        Self {
            banner: Pin::Scroll,
            history: History {
                source: Feed::Hosts,
                ..Self::session().history
            },
            above_input: None,
            input: Input::Filter,
            ..Self::session()
        }
    }

    pub(super) fn hosts(self) -> bool {
        self.history.source == Feed::Hosts
    }

    pub(super) fn parse(text: &str, yaml: bool) -> Result<Self, String> {
        let def: Self = if yaml {
            yaml_serde::from_str(text).map_err(|e| e.to_string())?
        } else {
            serde_json::from_str(text).map_err(|e| e.to_string())?
        };
        if def.version != 1 {
            return Err("expected version 1".into());
        }
        if !(1..=100).contains(&def.history.window_percent) {
            return Err("history.window_percent must be 1..100".into());
        }
        if def.hosts() != (def.input == Input::Filter) {
            return Err("input must bind draft to events or filter to hosts".into());
        }
        if def.hosts() && def.above_input.is_some() {
            return Err("above_input needs a steps source, unavailable for hosts".into());
        }
        Ok(def)
    }

    pub fn read(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path} {e}"))?;
        Self::parse(&text, path.ends_with(".yaml") || path.ends_with(".yml"))
            .map_err(|e| format!("{path} {e}"))
    }
}
