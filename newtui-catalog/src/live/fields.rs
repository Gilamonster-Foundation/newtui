//! Three editor instances share the same container and have separate drafts,
//! shortcut prefixes, undo stacks and cursors. The form owns focus.
use newtui::{
    editor::{press, Command, Edit, Editor, Key as Stroke, Mode, Step, Tab},
    Key,
};

pub(super) struct Fields {
    pub open: bool,
    pub selected: usize,
    pub blurred: bool,
    pub inputs: [Editor; 3],
    pub notice: Option<String>,
}

impl Default for Fields {
    fn default() -> Self {
        let mut inputs = [
            Editor::single_line(Edit::Emacs),
            Editor::single_line(Edit::Nano),
            Editor::new(Edit::Vi),
        ];
        inputs[0].set_text("eu-west");
        inputs[1].set_text("canary");
        inputs[2].set_text("Verify the health checks in Amsterdam.\nKeep Virginia online.");
        Self {
            open: false,
            selected: 0,
            blurred: false,
            inputs,
            notice: None,
        }
    }
}

pub(super) fn cycle(editor: &mut Editor) {
    editor.set_mode(match editor.edit() {
        Edit::Emacs => Edit::Nano,
        Edit::Nano => Edit::Vi,
        Edit::Vi => Edit::Emacs,
    });
}

pub(super) fn label(editor: &Editor) -> &'static str {
    match editor.mode() {
        Some(Mode::Normal) => "vi NORMAL",
        Some(Mode::Visual) => "vi VISUAL",
        Some(Mode::Insert) => "vi INSERT",
        None if editor.edit() == Edit::Nano => "nano",
        None => "emacs",
    }
}

pub(super) fn command(key: Key) -> Option<Command> {
    let input = match key {
        Key::Char(c) => Stroke::Char(c),
        Key::Backspace => Stroke::Backspace,
        Key::Left => Stroke::Left,
        Key::Right => Stroke::Right,
        Key::Home | Key::Ctrl('a') => Stroke::Home,
        Key::End | Key::Ctrl('e') => Stroke::End,
        Key::Ctrl('d') => Stroke::Delete,
        Key::Esc => Stroke::Esc,
        Key::Enter => return Some(Command::Submit),
        Key::Ctrl('j') => return Some(Command::Newline),
        Key::Ctrl('u') => return Some(Command::Clear),
        _ => return None,
    };
    Some(Command::Key(press(input)))
}

impl Fields {
    pub fn active(&self) -> bool {
        self.open && !self.blurred
    }

    fn move_by(&mut self, offset: usize) {
        self.selected = (self.selected + offset % self.inputs.len()) % self.inputs.len();
    }

    pub fn key(&mut self, key: Key) {
        self.notice = None;
        match key {
            Key::Tab => self.move_by(1),
            Key::BackTab => self.move_by(self.inputs.len() - 1),
            _ => {
                if let Some(request) = command(key) {
                    self.apply(request);
                }
            }
        }
    }

    pub fn apply(&mut self, request: Command) {
        self.notice = None;
        let step = self.inputs[self.selected].command(request);
        match step {
            Step::Tab(Tab::Next) => self.move_by(1),
            Step::Tab(Tab::Prev(n)) => self.move_by(self.inputs.len() - n % self.inputs.len()),
            Step::Tab(Tab::Goto(n)) => {
                self.selected = n.saturating_sub(1).min(self.inputs.len() - 1)
            }
            Step::Submit | Step::SubmitQuit => {
                if let Some(index) = self
                    .inputs
                    .iter()
                    .position(|field| field.text().trim().is_empty())
                {
                    self.selected = index;
                    self.notice = Some("This field needs a value.".into());
                } else {
                    self.notice = Some("Draft checked locally. Nothing was deployed.".into());
                    if step == Step::SubmitQuit {
                        self.open = false;
                    }
                }
            }
            Step::Eof => self.open = false,
            Step::Continue | Step::Ignored => {
                self.notice = self.inputs[self.selected].take_message()
            }
        }
    }
}
