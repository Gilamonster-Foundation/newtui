use crate::{Key, Keymap};

/// A request to an accordion. See [`super::Action`] for its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Return to a header or leave the list.
    Back,
    /// Switch the selected item's expansion.
    Toggle,
    /// Pin the selected body open.
    Expand,
    /// Fold the selected body.
    Collapse,
    /// Give the interactive detail focus.
    EnterChild,
    /// Focus a host item by the zero-based index returned by the layout.
    Select(usize),
    /// Select the next header.
    Next,
    /// Select the previous header.
    Previous,
    /// Scroll a line up, then move to the preceding header at the edge.
    ScrollUp,
    /// Scroll a line down, then move to the following header at the edge.
    ScrollDown,
    /// Scroll back one page.
    PageUp,
    /// Scroll forward one page.
    PageDown,
    /// Return to the latest work.
    Follow,
}

const DEFAULTS: [(Key, Command); 13] = [
    (Key::Esc, Command::Back),
    (Key::Enter, Command::Toggle),
    (Key::Char(' '), Command::Toggle),
    (Key::Right, Command::Expand),
    (Key::Left, Command::Collapse),
    (Key::Char('i'), Command::EnterChild),
    (Key::Tab, Command::Next),
    (Key::BackTab, Command::Previous),
    (Key::Up, Command::ScrollUp),
    (Key::Down, Command::ScrollDown),
    (Key::PageUp, Command::PageUp),
    (Key::PageDown, Command::PageDown),
    (Key::End, Command::Follow),
];

impl Command {
    /// Start with the keys used by [`super::Accordion::dispatch`].
    /// Customize with [`Keymap::replace`] or start empty with [`Keymap::new`].
    #[must_use]
    pub fn bindings() -> Keymap<Key, Self> {
        DEFAULTS.into()
    }

    pub(super) fn lookup(key: Key) -> Option<Self> {
        DEFAULTS
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, action)| *action)
    }

    pub(super) fn primary(self) -> Option<Key> {
        DEFAULTS
            .iter()
            .find(|(_, a)| *a == self)
            .map(|(key, _)| *key)
    }
}
