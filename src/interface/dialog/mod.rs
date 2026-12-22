//! A prompt is an attachment to a node. Its text stays with the host.
//! Resolve symbolic replies at open time. No option has built-in semantics.
mod projection;
mod responses;
mod session;
use super::{Bindings, Invalid, Source};
use crate::Fingerprint;
pub use projection::{Button, Hit, Projection, Window};
pub use responses::{ResponseLayout, ResponsePage};
pub use session::{Command, Dialog, Step};
use std::collections::BTreeSet;

/// Which area limits the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Placement {
    /// Overlay the runtime's full viewport.
    Screen,
    /// Clip to a leaf, or to the visible body of an addressed occurrence.
    Parent,
}

/// Initial alignment, restored by [`Dialog::reset_position`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Alignment {
    /// Place the dialog at the start of both axes.
    TopLeft,
    /// Distribute unused space equally on both sides of the dialog.
    Center,
}

/// A positive request, always clamped to the area actually available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(
        tag = "unit",
        content = "value",
        rename_all = "snake_case",
        deny_unknown_fields
    )
)]
pub enum Dimension {
    /// Fixed number of terminal rows or columns.
    Cells(u16),
    /// A share of the available rows or columns, from 1 to 100.
    Percent(u16),
}

impl Dimension {
    fn valid(self) -> bool {
        matches!(self, Self::Cells(1..) | Self::Percent(1..=100))
    }

    pub(super) fn fit(self, available: u16) -> u16 {
        match self {
            Self::Cells(n) => n.min(available),
            Self::Percent(p) => {
                let scaled = u32::from(available) * u32::from(p) / 100;
                u16::try_from(scaled)
                    .unwrap_or(available)
                    .max(1)
                    .min(available)
            }
        }
    }

    fn fingerprint(self, f: Fingerprint) -> Fingerprint {
        match self {
            Self::Cells(c) => f.and("cells").and(c),
            Self::Percent(p) => f.and("percent").and(p),
        }
    }
}

/// How the host should interpret the bound text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Format {
    /// Use the host's Markdown renderer.
    Markdown,
    /// Literal text. Preserve spacing and do not infer a programming language.
    Preformatted,
}

/// A bound text body with its own wrapping policy, limits and scroll position.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Block {
    /// Host binding for the retained text.
    pub source: String,
    /// Semantic presentation for this block.
    pub format: Format,
    /// Reflow the body at the granted width.
    pub wrap: bool,
    /// Accept independent scroll requests. A static block clips overflow.
    pub scroll: bool,
    /// Positive upper bound on the number of visible rows.
    pub max_rows: u16,
    /// Positive width limit. When omitted use all the inner width.
    #[cfg_attr(feature = "layout-documents", serde(default = "unlimited"))]
    pub max_columns: u16,
}

#[cfg(feature = "layout-documents")]
fn unlimited() -> u16 {
    u16::MAX
}

/// One action in declaration order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Response {
    /// The displayed caption, independent of the returned value.
    pub label: String,
    /// Symbol that must resolve to a host value before presentation.
    pub value: String,
}

/// A caller-supplied definition, independent of content and live state.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "layout-documents",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Spec {
    /// Heading in the host's presentation.
    pub title: String,
    /// Which area to measure against.
    pub placement: Placement,
    /// Hold focus and suppress outside input until a result is produced.
    pub modal: bool,
    /// Position within the available area before any title drag.
    pub alignment: Alignment,
    /// Permit title-bar dragging within the screen or parent. Off by
    /// default in layout documents, independent of the resize handle.
    #[cfg_attr(feature = "layout-documents", serde(default))]
    pub draggable: bool,
    /// Allow a host to change the requested size interactively.
    pub resizable: bool,
    /// Width in columns or a percentage.
    pub width: Dimension,
    /// Height in rows or a percentage.
    pub height: Dimension,
    /// Text regions in order.
    pub blocks: Vec<Block>,
    /// Possible completions. An empty list allows close only.
    pub responses: Vec<Response>,
    /// Symbol returned when dismissed without choosing a response.
    pub on_close: String,
}

fn readable(value: &str) -> bool {
    !value.trim().is_empty() && !value.chars().any(char::is_control)
}

impl Spec {
    pub(super) fn validate(&self, bindings: &Bindings, path: &str) -> Result<(), Invalid> {
        let fail = |field: &str, reason: &str| Invalid {
            path: format!("{path}.dialog.{field}"),
            reason: reason.to_owned(),
        };
        for (key, text) in [("title", &self.title), ("on_close", &self.on_close)] {
            if !readable(text) {
                return Err(fail(key, "expected nonempty single-line text"));
            }
        }
        for (key, dimension) in [("width", self.width), ("height", self.height)] {
            if !dimension.valid() {
                return Err(fail(key, "expected positive cells or 1..=100 percent"));
            }
        }
        if self.blocks.is_empty() {
            return Err(fail("blocks", "expected at least one block"));
        }
        for (i, block) in self.blocks.iter().enumerate() {
            let field = format!("blocks[{i}]");
            bindings.check(
                &block.source,
                Source::Host,
                &format!("{path}.dialog.{field}"),
                "source",
            )?;
            for (key, n) in [
                ("max_rows", block.max_rows),
                ("max_columns", block.max_columns),
            ] {
                if n == 0 {
                    return Err(fail(&format!("{field}.{key}"), "expected a positive limit"));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for (i, choice) in self.responses.iter().enumerate() {
            if !readable(&choice.label) {
                return Err(fail(
                    &format!("responses[{i}].label"),
                    "expected a readable caption",
                ));
            }
            if !readable(&choice.value) || !seen.insert(&choice.value) {
                return Err(fail(
                    &format!("responses[{i}].value"),
                    "expected a distinct response value",
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn fingerprint(&self, f: Fingerprint) -> Fingerprint {
        let mut f = self
            .height
            .fingerprint(self.width.fingerprint(f))
            .and(&self.title)
            .and(self.placement as u8)
            .and(self.modal)
            .and(self.alignment as u8)
            .and(self.draggable)
            .and(self.resizable)
            .and(&self.on_close)
            .and(self.blocks.len());
        for b in &self.blocks {
            f = f
                .and(&b.source)
                .and(b.format as u8)
                .and(b.wrap)
                .and(b.scroll)
                .and(b.max_rows)
                .and(b.max_columns);
        }
        f = f.and(self.responses.len());
        for response in &self.responses {
            f = f.and(&response.label).and(&response.value);
        }
        f
    }
}
