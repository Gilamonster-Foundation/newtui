//! Editing presets adapted from Gilamonster-Foundation/newt-agent's
//! `newt-tui/src/rich_input.rs` (Apache-2.0). Host policy stays outside.

use super::{buffer::type_key, press, Bindings, Command, Edit, Editor, Input, Key, Mode};

/// A Vi request to the enclosing tab container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    /// Visit the next tab.
    Next,
    /// Move back this many tabs.
    Prev(usize),
    /// Visit this one-based tab number.
    Goto(usize),
}

/// Result of a single input. Submission, clearing after acceptance, closing
/// a container and navigation all remain the enclosing application's choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// No binding. The caller may route it elsewhere.
    Ignored,
    /// Handled locally.
    Continue,
    /// Request acceptance without clearing the value.
    Submit,
    /// Request acceptance and exit.
    SubmitQuit,
    /// Request exit without submission.
    Eof,
    /// Request navigation.
    Tab(Tab),
}

impl Editor {
    /// Use only the supplied commands in the active context. Plain characters
    /// still enter text or provide a literal search/replacement operand.
    pub fn handle_with(&mut self, input: Input, bindings: &Bindings) -> Step {
        let normal = matches!(self.mode(), Some(Mode::Normal | Mode::Visual)) && !self.vi.literal();
        let map = if normal {
            &bindings.normal
        } else {
            &bindings.text
        };
        // Some terminals set Shift in addition to sending the upper-case
        // character itself. An exact host chord takes precedence.
        let action = map.get(&input).or_else(|| {
            if input.shift && matches!(input.key, Key::Char(_)) {
                map.get(&Input {
                    shift: false,
                    ..input.clone()
                })
            } else {
                None
            }
        });
        if let Some(action) = action {
            self.command(action.clone())
        } else if !normal
            && !input.ctrl
            && !input.alt
            && matches!(input.key, Key::Char(c) if !c.is_control())
        {
            self.handle(input)
        } else {
            Step::Ignored
        }
    }

    /// Apply a logical command without involving a terminal.
    pub fn command(&mut self, command: Command) -> Step {
        if (self.ex().is_some() || self.confirming())
            && !matches!(command, Command::Key(_) | Command::Submit)
        {
            return Step::Ignored;
        }
        match command {
            Command::Key(input) => return self.handle(input),
            Command::Submit => return self.handle(press(Key::Enter)),
            Command::Newline => return self.newline(),
            Command::Clear => self.set_text(""),
            Command::Undo => {
                self.area.undo();
            }
            Command::Redo => {
                self.area.redo();
            }
            Command::Exit => return Step::Eof,
        }
        Step::Continue
    }

    fn newline(&mut self) -> Step {
        if !self.multiline || self.ex().is_some() || self.confirming() {
            return Step::Ignored;
        }
        self.area.insert_newline();
        self.cancel_selection();
        Step::Continue
    }

    /// Apply the preset directly. With both `editor` and `ratatui` enabled a
    /// Crossterm key press can be passed as `editor.handle(event.into())`.
    pub fn handle(&mut self, key: Input) -> Step {
        if self.confirming() || self.ex().is_some() {
            return self.vi.input(key, &mut self.area, self.multiline);
        }
        if key.key == Key::Null || matches!(key.key, Key::Char(c) if c.is_control()) {
            return Step::Ignored;
        }
        let ctrl = key.ctrl && !key.alt;
        if std::mem::take(&mut self.cx_pending) && ctrl && key.key == Key::Char('c') {
            return Step::Eof;
        }
        if ctrl {
            match key.key {
                Key::Char('x') if self.edit == Edit::Emacs => {
                    self.cx_pending = true;
                    return Step::Continue;
                }
                Key::Char('x') if self.edit == Edit::Nano => return Step::Eof,
                Key::Char('k') if self.edit == Edit::Nano => {
                    self.cut_line();
                    return Step::Continue;
                }
                Key::Char('u') if self.edit == Edit::Nano => {
                    self.area.paste();
                    return Step::Continue;
                }
                Key::Char('c') => {
                    self.set_text("");
                    self.vi.msg = Some("Ctrl-C to interrupt · Ctrl-D to exit".into());
                    return Step::Continue;
                }
                Key::Char('d') => {
                    return if self.lines().iter().all(String::is_empty) {
                        Step::Eof
                    } else {
                        Step::Submit
                    }
                }
                Key::Char('o') if self.edit != Edit::Vi => return self.newline(),
                Key::Char('m') if matches!(self.mode(), None | Some(Mode::Insert)) => {
                    return self.newline()
                }
                Key::Char('g') if self.edit == Edit::Nano => return self.help(),
                Key::Char('h') if self.edit == Edit::Emacs => return self.help(),
                _ => {}
            }
        }
        if key.key == Key::Enter {
            return if key.shift {
                self.newline()
            } else {
                Step::Submit
            };
        }
        if self.edit == Edit::Vi {
            self.vi.input(key, &mut self.area, self.multiline)
        } else {
            type_key(&mut self.area, key);
            Step::Continue
        }
    }

    fn help(&mut self) -> Step {
        self.vi.msg = Some(help_text(self.edit));
        Step::Continue
    }
}

/// Overview of a preset's default commands.
#[must_use]
pub fn help_text(edit: Edit) -> String {
    match edit {
        Edit::Vi => [
            "vi  Esc=NORMAL · i I a A o O=insert · :w=send · :wq=send+end · :q=quit · :jumps :help",
            "    move: h j k l · w b e · 0 ^ $ · gg G · f F t T ; , · Ctrl-O/Ctrl-I jumps",
            "    edit: x X · dd dw D C s S r · yy p · J join · u Ctrl-R · d/c/y+motion · v select",
        ]
        .join("\n"),
        Edit::Nano => {
            "nano  Enter=submit · Ctrl-O or Shift-Enter=newline · ^K=cut · ^U=uncut · ^X=exit · ^G=help".to_owned()
        }
        Edit::Emacs => {
            "emacs  Enter=submit · Ctrl-O or Shift-Enter=newline · C-x C-c=exit · Ctrl-h=help"
                .to_owned()
        }
    }
}
