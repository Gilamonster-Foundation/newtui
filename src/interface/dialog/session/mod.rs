use super::{Block, Placement, Projection, ResponseLayout, Spec};
use crate::{
    components::{accordion::DuplicateId, fold_list::FoldRow},
    interface::{
        runtime::{Inputs, Intent, Runtime},
        scrollbar::Scrollbars,
        Address, Invalid,
    },
    layout::{ModalSize, Rect},
};

mod input;
mod pointer;
pub use input::Command;

/// One outcome per event. Only the host can act on a result.
#[derive(Debug, PartialEq, Eq)]
pub enum Step<T> {
    /// The dialog consumed the event without finishing.
    Handled,
    /// An underlying control received the event in non-modal mode.
    Background(Intent),
    /// A response was chosen.
    Completed(T),
    /// Dismissed, without choosing a response.
    Closed(T),
}

struct Values<T> {
    choices: Vec<T>,
    close: T,
}

/// A temporary focus owner. The existing runtime remains intact underneath.
/// Drop this session after receiving a completion or dismissal.
pub struct Dialog<'a, T> {
    runtime: &'a mut Runtime,
    owner: Address,
    child_source: Option<String>,
    spec: Spec,
    values: Option<Values<T>>,
    selected: usize,
    active: usize,
    focused: bool,
    requested: Option<(u16, u16)>,
    // Relative to the owner, so a parent can move without losing a manual placement.
    position: Option<(u16, u16)>,
    offsets: Vec<(usize, usize)>,
    view: Option<Projection>,
    styles: Scrollbars,
    response_layout: Option<ResponseLayout>,
    drag: Option<pointer::Drag>,
}

impl<'a, T> Dialog<'a, T> {
    /// Resolve every symbol before taking focus, including the close outcome.
    /// The resolver is a lookup. Apply host effects only to a returned result.
    ///
    /// # Errors
    /// Fails on an unknown target, missing definition or unresolved result.
    pub fn open(
        runtime: &'a mut Runtime,
        owner: Address,
        mut resolve: impl FnMut(&str) -> Option<T>,
    ) -> Result<Self, Invalid> {
        let error = |field: &str, reason: String| Invalid {
            path: format!("{}.dialog{field}", owner.node),
            reason,
        };
        let spec = runtime
            .layout()
            .node(&owner.node)
            .and_then(|n| n.dialog.as_deref())
            .ok_or_else(|| error("", "no dialog at target".into()))?
            .clone();
        let child_source = runtime.child_source(&owner).map(str::to_owned);
        if let Some(key) = owner.occurrence.as_deref() {
            if child_source.is_none() {
                return Err(error("", format!("no interactive occurrence {key:?}")));
            }
        }
        let mut choices = Vec::with_capacity(spec.responses.len());
        for (index, r) in spec.responses.iter().enumerate() {
            choices.push(resolve(&r.value).ok_or_else(|| {
                error(
                    &format!(".responses[{index}].value"),
                    format!("unknown outcome {:?}", r.value),
                )
            })?);
        }
        let close = resolve(&spec.on_close)
            .ok_or_else(|| error(".on_close", format!("unknown outcome {:?}", spec.on_close)))?;
        let active = spec
            .blocks
            .iter()
            .position(|b| b.scroll)
            .unwrap_or_default();
        let offsets = vec![(0, 0); spec.blocks.len()];
        Ok(Self {
            runtime,
            owner,
            child_source,
            spec,
            values: Some(Values { choices, close }),
            selected: 0,
            active,
            focused: true,
            requested: None,
            position: None,
            offsets,
            view: None,
            styles: Scrollbars::default(),
            response_layout: None,
            drag: None,
        })
    }

    /// The validated prompt in use.
    #[must_use]
    pub fn spec(&self) -> &Spec {
        &self.spec
    }

    /// Inspect the underlying layout without allowing input to bypass focus.
    #[must_use]
    pub fn runtime(&self) -> &Runtime {
        self.runtime
    }

    /// Does the dialog own keyboard input right now?
    #[must_use]
    pub fn focused(&self) -> bool {
        self.focused && self.values.is_some()
    }

    /// Bring an open non-modal dialog back to the keyboard.
    pub fn focus(&mut self) {
        self.focused = self.values.is_some();
    }

    /// Index of the current response, if any.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        (!self.spec.responses.is_empty()).then_some(self.selected)
    }

    /// Block targeted by the scroll commands.
    #[must_use]
    pub fn active_block(&self) -> usize {
        self.active
    }

    /// Change the host viewport. Reproject before accepting pointer input.
    pub fn resize(&mut self, area: Rect) {
        self.release();
        self.runtime.resize(area);
        self.view = None;
    }

    /// Update the underlying data without releasing keyboard capture.
    ///
    /// # Errors
    /// Duplicate occurrences leave the previous state in place.
    pub fn refresh(&mut self, inputs: &Inputs, area: Rect) -> Result<(), DuplicateId> {
        self.release();
        self.runtime.refresh(inputs, area)?;
        self.view = None;
        Ok(())
    }

    /// Accept a host-decoded resize request. The next projection clamps it.
    pub fn resize_to(&mut self, width: u16, height: u16) {
        self.release();
        self.request_size(width, height);
    }

    fn request_size(&mut self, width: u16, height: u16) {
        if self.spec.resizable {
            self.requested = Some((width.max(8), ModalSize::new(height).requested()));
            self.view = None;
        }
    }

    /// Return to the declared alignment without changing size or content.
    pub fn reset_position(&mut self) {
        self.release();
        self.position = None;
        self.view = None;
    }

    /// Restore the definition's relative dimensions.
    pub fn reset_size(&mut self) {
        self.release();
        self.requested = None;
        self.view = None;
    }

    /// Choose a row, a column or automatic sizing and opt into page
    /// controls. Paint them with [`Projection::response_page`]. Reproject before
    /// painting or accepting pointer input. Selection and typed values stay put.
    pub fn set_response_layout(&mut self, layout: ResponseLayout) {
        if self.response_layout != Some(layout) {
            self.release();
            self.response_layout = Some(layout);
            self.view = None;
        }
    }

    /// Measure each block at the actual granted width. Return its maximum
    /// line width and visual row count, using the host's drawing rules.
    pub fn project(&mut self, measure: impl FnMut(&Block, u16) -> (usize, usize)) -> &Projection {
        let bounds = self.bounds();
        let area = self.spec.surface(bounds, self.requested, self.position);
        let frame = self
            .spec
            .frame(bounds, area, self.styles, self.response_layout);
        let mut plan = self
            .spec
            .project(frame, self.active, &mut self.offsets, measure);
        plan.select(self.selected);
        self.view.insert(plan)
    }

    /// Last assignment, absent before measurement and after geometry changes.
    #[must_use]
    pub fn view(&self) -> Option<&Projection> {
        self.view.as_ref()
    }

    fn bounds(&self) -> Rect {
        // A new table under the same item ID cannot inherit this prompt.
        if self.values.is_none()
            || self.runtime.child_source(&self.owner) != self.child_source.as_deref()
        {
            return Rect::default();
        }
        if self.spec.placement == Placement::Screen {
            return self.runtime.viewport();
        }
        let Some(place) = self.runtime.region(&self.owner.node) else {
            return Rect::default();
        };
        let mut area = place.region.area;
        if let Some(key) = self.owner.occurrence.as_deref() {
            let Some(list) = self.runtime.list(&self.owner.node) else {
                return Rect::default();
            };
            let Some(index) = list.items().iter().position(|i| i.id == key) else {
                return Rect::default();
            };
            let rows = list.layout();
            let body = |row: &FoldRow| matches!(row,FoldRow::Body{item,..} if *item==index);
            let Some(first) = rows.iter().position(body) else {
                return Rect::default();
            };
            let count = rows[first..].iter().take_while(|r| body(r)).count();
            let start = u16::try_from(first).unwrap_or(u16::MAX).min(area.height);
            area.y = area.y.saturating_add(start);
            area.height = u16::try_from(count)
                .unwrap_or(u16::MAX)
                .min(area.height - start);
        }
        area
    }
}
