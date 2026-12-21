use super::{Dialog, Step};
use crate::{components::accordion, Key, Keymap};

/// Logical controls. Bind host events directly or customize the suggested keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Select the next response.
    Next,
    /// Select the previous response.
    Previous,
    /// Activate the visible selection.
    Accept,
    /// Return the supplied close value.
    Close,
    /// Return focus to the background if allowed.
    Release,
    /// Switch the block targeted by scroll commands.
    NextBlock,
    /// Scroll up one row.
    Up,
    /// Scroll down one row.
    Down,
    /// Move up a block viewport.
    PageUp,
    /// Move down a block viewport.
    PageDown,
    /// Move toward the first column of an unwrapped block.
    PanLeft,
    /// Move toward the last column of an unwrapped block.
    PanRight,
}

impl Command {
    /// A starting point. An empty map or a host's own event type works too.
    #[must_use]
    pub fn bindings() -> Keymap<Key, Self> {
        [
            (Key::Tab, Self::Next),
            (Key::BackTab, Self::Previous),
            (Key::Right, Self::Next),
            (Key::Left, Self::Previous),
            (Key::Enter, Self::Accept),
            (Key::Esc, Self::Close),
            (Key::Ctrl('o'), Self::Release),
            (Key::Ctrl('b'), Self::NextBlock),
            (Key::Up, Self::Up),
            (Key::Down, Self::Down),
            (Key::PageUp, Self::PageUp),
            (Key::PageDown, Self::PageDown),
            (Key::Ctrl('h'), Self::PanLeft),
            (Key::Ctrl('l'), Self::PanRight),
        ]
        .into()
    }
}

impl<T> Dialog<'_, T> {
    /// Route one key with the provided bindings and default background map.
    pub fn key(&mut self, key: Key, bindings: &Keymap<Key, Command>) -> Step<T> {
        self.key_with(key, bindings, &accordion::Command::bindings())
    }

    /// Route keys through both of the host's focus-specific keymaps.
    pub fn key_with(
        &mut self,
        key: Key,
        bindings: &Keymap<Key, Command>,
        background: &Keymap<Key, accordion::Command>,
    ) -> Step<T> {
        if self.values.is_none() {
            return Step::Handled;
        }
        if self.focused {
            return bindings
                .get(&key)
                .map_or(Step::Handled, |c| self.command(*c));
        }
        let intent = self.runtime.dispatch_with(key, background);
        self.invalidate_moved();
        Step::Background(intent)
    }

    pub(super) fn invalidate_moved(&mut self) {
        if self
            .view
            .as_ref()
            .is_some_and(|view| view.bounds != self.bounds())
        {
            self.view = None;
        }
    }

    /// Apply a host command to the focused dialog.
    pub fn command(&mut self, c: Command) -> Step<T> {
        self.release();
        if !self.focused() {
            return Step::Handled;
        }
        match c {
            Command::Close => return self.finish(None),
            Command::Accept => return self.finish(Some(self.selected)),
            Command::Release => self.focused = self.spec.modal,
            Command::Next | Command::Previous => {
                let n = self.spec.responses.len();
                if n != 0 {
                    self.selected = if c == Command::Next {
                        (self.selected + 1) % n
                    } else {
                        self.selected.checked_sub(1).unwrap_or(n - 1)
                    };
                    if let Some(p) = self.view.as_mut() {
                        p.select(self.selected, n);
                    }
                }
            }
            Command::NextBlock => {
                let n = self.spec.blocks.len();
                if let Some(index) = (1..=n)
                    .map(|i| (self.active + i) % n)
                    .find(|&i| self.spec.blocks[i].scroll)
                {
                    self.active = index;
                }
            }
            Command::Up => self.scroll(-1, 0),
            Command::Down => self.scroll(1, 0),
            Command::PageUp | Command::PageDown => {
                let h = self
                    .view
                    .as_ref()
                    .map_or(0, |p| p.blocks[self.active].area.height);
                let jump = isize::try_from(h).unwrap_or(isize::MAX);
                self.scroll(if c == Command::PageUp { -jump } else { jump }, 0);
            }
            Command::PanLeft => self.scroll(0, -1),
            Command::PanRight => self.scroll(0, 1),
        }
        Step::Handled
    }

    pub(super) fn scroll(&mut self, rows: isize, columns: isize) {
        let Some(w) = self.view.as_mut().map(|v| &mut v.blocks[self.active]) else {
            return;
        };
        if w.area.height == 0 {
            return;
        }
        w.row = w.row.saturating_add_signed(rows).min(w.last_row);
        w.column = w.column.saturating_add_signed(columns).min(w.last_column);
        self.offsets[self.active] = (w.row, w.column);
    }

    pub(super) fn finish(&mut self, response: Option<usize>) -> Step<T> {
        if let Some(index) = response {
            if !self
                .view
                .as_ref()
                .is_some_and(|p| p.buttons.iter().any(|b| b.index == index))
            {
                return Step::Handled;
            }
        }
        let Some(mut values) = self.values.take() else {
            return Step::Handled;
        };
        self.view = None;
        match response {
            Some(index) => Step::Completed(values.choices.swap_remove(index)),
            None => Step::Closed(values.close),
        }
    }
}
