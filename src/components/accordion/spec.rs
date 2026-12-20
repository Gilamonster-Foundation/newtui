/// The host's policy when a live occurrence completes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnFinish {
    /// Close automatic windows and preserve explicit choices.
    FoldAutomatic,
    /// Close all completed windows, including pinned ones.
    FoldAll,
    /// Keep the last expansion state.
    Keep,
}

/// Multiple bodies may be open. Configure their automatic behavior independently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccordionSpec {
    /// Outer viewport height in rows.
    pub height: usize,
    /// Maximum body rows per open item.
    pub window: usize,
    /// Start with the latest live job in view.
    pub follow_latest: bool,
    /// Automatically open work that starts.
    pub expand_on_start: bool,
    /// Completion behavior.
    pub on_finish: OnFinish,
}

impl AccordionSpec {
    /// Live-tail defaults with manual choices taking precedence.
    #[must_use]
    pub fn new(height: usize, window: usize) -> Self {
        Self {
            height,
            window,
            follow_latest: true,
            expand_on_start: true,
            on_finish: OnFinish::FoldAutomatic,
        }
    }

    pub(super) fn cap(self) -> usize {
        self.window.min(self.height.saturating_sub(1))
    }
}

/// Host-owned source. Many items can point to the same source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    /// Opaque host lookup key.
    pub source: String,
    /// Number of retained display rows after wrapping.
    pub rows: usize,
    /// Whether the host can route keyboard input into this detail.
    pub interactive: bool,
}

/// One occurrence. Keep its ID stable across updates and unique within a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Identity, independent of display order and detail source.
    pub id: String,
    /// Host-supplied summary.
    pub summary: String,
    /// Host-supplied status, for example a duration or failure count.
    pub status: String,
    /// Whether work is still in progress.
    pub active: bool,
    /// None when the host no longer retains the body.
    pub detail: Option<Detail>,
}

impl Item {
    /// A finished summary with unavailable detail.
    #[must_use]
    pub fn new(id: &str, summary: &str, status: &str) -> Self {
        Self {
            id: id.into(),
            summary: summary.into(),
            status: status.into(),
            active: false,
            detail: None,
        }
    }
    /// Set current activity without prescribing its presentation.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
    /// Attach a read-only host body.
    #[must_use]
    pub fn detail(mut self, source: &str, rows: usize) -> Self {
        self.detail = Some(Detail {
            source: source.into(),
            rows,
            interactive: false,
        });
        self
    }
    /// Attach an interactive child. The host forwards typed child actions.
    #[must_use]
    pub fn child(mut self, source: &str, rows: usize) -> Self {
        self.detail = Some(Detail {
            source: source.into(),
            rows,
            interactive: true,
        });
        self
    }
    /// Host lookup key, when detail is retained.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        self.detail.as_ref().map(|d| d.source.as_str())
    }
    pub(super) fn rows(&self) -> usize {
        self.detail.as_ref().map_or(0, |d| d.rows)
    }
}

/// A repeated occurrence ID, rejected before changing the current list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateId(pub String);

impl std::fmt::Display for DuplicateId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "duplicate accordion occurrence {:?}", self.0)
    }
}
impl std::error::Error for DuplicateId {}

/// A copy of the interaction state for one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reading {
    /// Current expansion intent, even while waiting for the first row.
    pub expanded: bool,
    /// Explicit reader override, if any.
    pub manual: Option<bool>,
    /// Top row remembered independently of expansion.
    pub offset: usize,
    /// Whether the next live append should keep the tail visible.
    pub tail: bool,
}

impl Reading {
    pub(super) fn update(spec: AccordionSpec, prior: Option<(&Item, Self)>, item: &Item) -> Self {
        let mut r = prior.map_or_else(Self::default, |(_, r)| r);
        let was_live = prior.is_some_and(|(old, _)| old.active);
        let replaced = prior.is_some_and(|(old, _)| old.source() != item.source());
        if item.active && !was_live {
            r.expanded = r.manual.unwrap_or(spec.expand_on_start);
            r.tail = true;
        }
        if !item.active && was_live && spec.on_finish != OnFinish::Keep {
            if spec.on_finish == OnFinish::FoldAll && r.manual == Some(true) {
                r.manual = None;
            }
            // A detached reader is still inspecting the live body. End
            // restores automatic folding, without clearing explicit pins.
            let reading =
                r.expanded && !r.tail && !replaced && spec.on_finish == OnFinish::FoldAutomatic;
            r.expanded = r.manual.unwrap_or(reading);
        }
        if replaced {
            r.offset = 0;
            r.tail = item.active;
        }
        r
    }

    pub(super) fn clamp(&mut self, item: &Item, cap: usize) {
        if cap > 0 {
            let max = item.rows().saturating_sub(cap);
            self.offset = if self.tail { max } else { self.offset.min(max) };
        }
        self.tail &= item.active;
    }
}

#[cfg(test)]
mod regression {
    //! #66: finishing a job used to hide the range being read.
    use super::super::{Accordion, AccordionSpec, Action, Item};
    use crate::Key;
    fn job(active: bool, rows: usize) -> Item {
        Item::new("build", "Build", "")
            .active(active)
            .detail("log", rows)
    }

    #[test]
    fn reading_earlier_output_keeps_the_window_open_through_completion() {
        let mut list = Accordion::new(AccordionSpec::new(20, 7), [job(true, 20)]).unwrap();
        assert_eq!(list.dispatch(Key::PageUp), Action::Scrolled(6));
        list.refresh([job(true, 27)]).unwrap();
        list.refresh([job(false, 29)]).unwrap();
        assert_eq!(list.window("build"), Some(6..13));
        assert!(!list.following());
    }

    #[test]
    fn replacing_the_source_cannot_pin_an_unread_body_on_completion() {
        let mut list = Accordion::new(AccordionSpec::new(20, 7), [job(true, 20)]).unwrap();
        list.dispatch(Key::PageUp);
        list.refresh([job(false, 0).detail("replacement", 100)])
            .unwrap();
        assert_eq!(list.window("build"), Some(0..0));
        assert_eq!(list.reading("build").unwrap().offset, 0);
    }

    #[test]
    fn end_resumes_automatic_folding_without_unpinning_a_manual_choice() {
        for pinned in [false, true] {
            let mut list = Accordion::new(AccordionSpec::new(20, 7), [job(true, 20)]).unwrap();
            if pinned {
                list.dispatch(Key::Right);
            }
            list.dispatch(Key::PageUp);
            list.dispatch(Key::End);
            list.refresh([job(false, 29)]).unwrap();
            assert_eq!(
                list.window("build"),
                Some(if pinned { 22..29 } else { 0..0 })
            );
        }
    }
}
