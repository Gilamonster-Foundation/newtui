//! The same editing behavior drives the multiline prompt and one-line filter.
//! The scene decides where a submission goes and how to display feedback.
use super::{Focus, Scene, Slot};
use crate::live::keys::{Shortcut, Shortcuts};
use newtui::{
    editor::{Command, Edit, Mode, Step},
    Key,
};

impl Scene {
    pub(in crate::live) fn accepts_input(&self) -> bool {
        self.focus() == Focus::Input
            && self
                .ui
                .region(self.def.id(Slot::Footer))
                .is_some_and(|p| p.enabled)
    }

    pub(super) fn edit_key(&mut self, key: Key) {
        if let Some(command) = crate::live::fields::command(key) {
            self.preset(command);
        }
    }

    pub(in crate::live) fn preset(&mut self, key: Command) {
        self.notice = None;
        match self.editor.command(key) {
            Step::Submit | Step::SubmitQuit => self.submit(),
            Step::Eof => self.notice = Some("Exit requested. The demo keeps your draft.".into()),
            Step::Tab(_) => self.notice = Some("Tab navigation requested".into()),
            Step::Continue | Step::Ignored => self.notice = self.editor.take_message(),
        }
        if self.def.hosts() {
            self.refresh();
        } else {
            self.measure();
        }
    }

    pub(in crate::live) fn edit_status(&self, keys: &Shortcuts) -> Option<String> {
        if self.editor.confirming() {
            return Some("Submit and exit? [y/N]".into());
        }
        if let Some(cmd) = self.editor.ex() {
            return Some(format!(":{cmd}"));
        }
        if let Some(text) = &self.notice {
            return text.lines().next().map(str::to_owned);
        }
        if self.editor.edit() == Edit::Emacs {
            return None;
        }
        let name = crate::live::fields::label(&self.editor);
        let label = |key| keys.label(Shortcut::Edit(key));
        let hint = match self.editor.mode() {
            Some(Mode::Visual) => "y copy    d cut".to_string(),
            Some(Mode::Normal) => "i insert    :help".to_string(),
            Some(Mode::Insert) => format!("{} normal", label(Key::Esc)),
            None => "Ctrl+g help".into(),
        };
        Some(format!(
            "{name}    {hint}    {} submit    {} history",
            label(Key::Enter),
            label(Key::Tab)
        ))
    }
}
