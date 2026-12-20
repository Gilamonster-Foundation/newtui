use super::{Input, Key};
use crate::Keymap;

/// A key without modifiers.
#[must_use]
pub fn press(key: Key) -> Input {
    Input {
        key,
        ..Input::default()
    }
}

/// A Control chord, e.g. `ctrl('s')`.
#[must_use]
pub fn ctrl(c: char) -> Input {
    Input {
        ctrl: true,
        ..press(Key::Char(c))
    }
}

/// A logical edit a host can trigger from a key, button or menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Send an input to the selected editing preset.
    Key(Input),
    /// Accept the active command line, or ask the host to accept the field.
    Submit,
    /// Insert a row in a multiline mount.
    Newline,
    /// Replace the draft with an empty field.
    Clear,
    /// Reverse one change.
    Undo,
    /// Reapply a change.
    Redo,
    /// Ask the host to leave without modifying the draft.
    Exit,
}

/// Host-owned maps for ordinary editing and Vi Normal mode. Choose
/// [`Bindings::default`] to customize the presets, or [`Bindings::new`]
/// to start with literal typing only.
#[derive(Clone, Debug)]
pub struct Bindings {
    /// Insert mode, command-line text, Emacs and Nano.
    pub text: Keymap<Input, Command>,
    /// Normal-mode motions and operators. Literal operands still use `text`.
    pub normal: Keymap<Input, Command>,
}

impl Bindings {
    /// Start without any shortcuts.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            text: Keymap::new(),
            normal: Keymap::new(),
        }
    }

    /// Replace all aliases for a command in both contexts.
    pub fn replace(&mut self, command: Command, keys: impl IntoIterator<Item = Input>) {
        let keys: Vec<_> = keys.into_iter().collect();
        self.text.replace(command.clone(), keys.iter().cloned());
        self.normal.replace(command, keys);
    }
}

impl Default for Bindings {
    fn default() -> Self {
        let mut text = Keymap::new();
        let mut pass = |input: Input| {
            text.bind(input.clone(), Command::Key(input));
        };
        for key in [
            Key::Esc,
            Key::Backspace,
            Key::Delete,
            Key::Tab,
            Key::Home,
            Key::End,
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::PageUp,
            Key::PageDown,
            Key::Copy,
            Key::Cut,
            Key::Paste,
        ] {
            pass(press(key));
            pass(Input {
                shift: true,
                ..press(key)
            });
        }
        for c in 'a'..='z' {
            pass(ctrl(c));
            pass(Input {
                alt: true,
                ..press(Key::Char(c))
            });
        }
        text.bind(press(Key::Enter), Command::Submit);
        text.bind(
            Input {
                shift: true,
                ..press(Key::Enter)
            },
            Command::Newline,
        );
        let mut normal = text.clone();
        for c in ' '..='~' {
            let key = press(Key::Char(c));
            normal.bind(key.clone(), Command::Key(key));
        }
        Self { text, normal }
    }
}
