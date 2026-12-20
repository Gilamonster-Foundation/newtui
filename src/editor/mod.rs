//! A local, embeddable editor for prompts, filters and data entry.
//!
//! The optional `editor` feature supplies a Ratatui widget and a headless
//! model. Each mount owns its cursor, undo stack, draft, prefixes and Vi
//! state. Hosts choose focus, shortcuts, validation and what to do with a
//! [`Step`]. No input loop, terminal setup, clipboard or file access.
//!
//! ```
//! use newtui::editor::{ctrl, press, Bindings, Command, Edit, Editor, Key, Step};
//!
//! let mut name = Editor::single_line(Edit::Nano);
//! let mut prompt = Editor::new(Edit::Vi);
//! let mut keys = Bindings::default();
//! keys.replace(Command::Submit, [ctrl('s')]);
//! name.insert("west");
//! prompt.insert("check release");
//! assert_eq!(prompt.handle_with(press(Key::Enter), &keys), Step::Ignored);
//! assert_eq!(prompt.handle_with(ctrl('s'), &keys), Step::Submit);
//! // Validate first. A rejected submission leaves the cursor and text intact.
//! assert_eq!(prompt.text(), "check release");
//! assert_eq!(name.text(), "west");
//! ```
//!
//! Render `&prompt` in any child rectangle. For a custom prompt line or
//! scrollback renderer, use [`Editor::lines`], [`Editor::cursor`] and
//! [`Editor::ex`] directly. Disable input by withholding events from the mount.

mod bindings;
mod buffer;
mod input;
mod render;
mod vi;

pub use bindings::{ctrl, press, Bindings, Command};
pub use input::{help_text, Step, Tab};
pub use ratatui_textarea::{Input, Key, WrapMode};
pub use vi::{Mode, Vi};

use ratatui_core::style::{Modifier, Style};
use ratatui_textarea::TextArea;

/// A preset for a single instance. Switching preserves the draft.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edit {
    /// Modeless editing with Emacs movement and a Ctrl-X prefix.
    #[default]
    Emacs,
    /// Modeless editing with Nano help and exit commands.
    Nano,
    /// Start in Insert mode and use Escape to enter Normal mode.
    Vi,
}

/// A value owned by the enclosing form, prompt or container.
/// Render with `frame.render_widget(&editor, inner)`.
#[derive(Clone)]
pub struct Editor {
    edit: Edit,
    vi: Vi,
    cx_pending: bool,
    multiline: bool,
    area: TextArea<'static>,
    placeholder: String,
    style: Style,
    cursor_style: Style,
    wrap: WrapMode,
}

impl Editor {
    /// Start an empty multiline draft.
    #[must_use]
    pub fn new(edit: Edit) -> Self {
        let mut editor = Self {
            edit,
            vi: Vi::new(),
            cx_pending: false,
            multiline: true,
            area: TextArea::default(),
            placeholder: String::new(),
            style: Style::default(),
            cursor_style: Style::default().add_modifier(Modifier::REVERSED),
            wrap: WrapMode::WordOrGlyph,
        };
        editor.apply_style();
        editor
    }

    /// A field that flattens pasted line endings and disallows new rows.
    #[must_use]
    pub fn single_line(edit: Edit) -> Self {
        let mut editor = Self::new(edit);
        editor.multiline = false;
        editor.set_wrap_mode(WrapMode::None);
        editor
    }

    /// The current preset, independent of any other mount.
    #[must_use]
    pub fn edit(&self) -> Edit {
        self.edit
    }

    /// Switch presets in place. Pending commands belong to the old preset.
    pub fn set_mode(&mut self, edit: Edit) {
        if self.edit != edit {
            self.edit = edit;
            self.vi = Vi::new();
            self.cx_pending = false;
            self.area.cancel_selection();
        }
    }

    /// The Vi mode if this instance is modal.
    #[must_use]
    pub fn mode(&self) -> Option<Mode> {
        (self.edit == Edit::Vi).then_some(self.vi.mode)
    }

    /// Text following a pending `:`, including an empty command line.
    #[must_use]
    pub fn ex(&self) -> Option<&str> {
        self.vi.ex.as_deref()
    }

    /// Whether an answer to a submit-and-exit request is pending.
    #[must_use]
    pub fn confirming(&self) -> bool {
        self.vi.confirm.is_some()
    }

    /// A pending Vi count, prefix or one-shot Normal command.
    #[must_use]
    pub fn pending(&self) -> bool {
        self.edit == Edit::Vi && self.vi.pending()
    }

    /// A transient hint for a custom status line.
    #[must_use]
    pub fn hint(&self) -> Option<&'static str> {
        self.vi.hint
    }

    /// Drain a one-time local message, such as `:jumps` or help.
    pub fn take_message(&mut self) -> Option<String> {
        self.vi.msg.take()
    }

    /// Move Vi state to another mount without copying its text or undo history.
    pub fn take_vi(&mut self) -> Vi {
        self.cancel_selection();
        std::mem::replace(&mut self.vi, Vi::new())
    }

    /// Resume a Vi user's editing state in another Vi field.
    pub fn restore_vi(&mut self, vi: Vi) {
        if self.edit == Edit::Vi {
            self.vi = vi;
        }
    }
}
