//! Modal editing adapted from Gilamonster-Foundation/newt-agent's
//! `newt-tui/src/vi.rs` (Apache-2.0). The host owns tab changes and exit.

mod motion;
mod normal;

use super::{
    buffer::{jump, step, type_key},
    help_text, Edit, Input, Key, Step,
};
use ratatui_textarea::{DataCursor, TextArea};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Confirm {
    SubmitQuit,
}

/// Vi's editing mode. The command line and confirmation are transient.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Commands and motions.
    Normal,
    /// Literal editing.
    Insert,
    /// Extend a character selection with motions, then yank, change or delete.
    Visual,
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    None,
    Op(char, usize),
    Replace,
    G,
    /// Awaiting the target char of an `f`/`F`/`t`/`T` char-search (the stored
    /// char is the search kind).
    Find(char),
}

/// State that can follow a Vi user between mounts. Never contains the draft.
/// Obtain it with [`super::Editor::take_vi`].
#[derive(Clone)]
pub struct Vi {
    pub(super) mode: Mode,
    pending: Pending,
    count: usize,
    /// `:`-command line buffer (`:wq`, `:q`, …); `Some` while active.
    pub(super) ex: Option<String>,
    /// A pending `[y/N]` confirmation (e.g. `:wq` → "send prompt then quit?").
    /// While `Some`, the next key is the answer — `y`/`Y` confirms, anything
    /// else cancels back to NORMAL editing.
    pub(super) confirm: Option<Confirm>,
    /// i_CTRL-O: run exactly one Normal command from INSERT, then resume INSERT.
    insert_normal: bool,
    /// Jumplist: positions we jumped *from*, older toward the front of `jback`;
    /// `jfwd` holds positions undone by Ctrl-O so Ctrl-I can redo them. Browser
    /// back/forward model. Each entry is a `(row, col)` cursor position.
    jback: Vec<DataCursor>,
    jfwd: Vec<DataCursor>,
    /// A one-shot message to print to scrollback (e.g. `:jumps` output).
    pub(super) msg: Option<String>,
    /// A transient nudge for the footer, never committed to scrollback
    /// The next key clears it.
    pub(super) hint: Option<&'static str>,
    /// Last `f`/`F`/`t`/`T` search as `(kind, target)`, for `;` (repeat) and
    /// `,` (repeat reversed).
    last_find: Option<(char, char)>,
}

impl Vi {
    pub(super) fn new() -> Self {
        Self {
            mode: Mode::Insert,
            pending: Pending::None,
            count: 0,
            ex: None,
            confirm: None,
            insert_normal: false,
            jback: Vec::new(),
            jfwd: Vec::new(),
            msg: None,
            hint: None,
            last_find: None,
        }
    }

    pub(super) fn reset_for_new_line(&mut self) {
        if self.mode == Mode::Visual {
            self.mode = Mode::Normal;
        }
        self.pending = Pending::None;
        self.count = 0;
        self.ex = None;
        self.confirm = None;
        self.hint = None;
        self.msg = None;
        self.insert_normal = false;
    }

    pub(super) fn pending(&self) -> bool {
        self.pending != Pending::None || self.count > 0 || self.insert_normal
    }

    pub(super) fn literal(&self) -> bool {
        matches!(self.pending, Pending::Find(_) | Pending::Replace)
            || self.ex.is_some()
            || self.confirm.is_some()
    }
    fn take_count(&mut self) -> usize {
        let n = self.count.max(1);
        self.count = 0;
        n
    }

    /// Record the current cursor position as a jump origin (and drop the forward
    /// history) — called just before a "far" motion (`gg`, `G`).
    fn record_jump(&mut self, ta: &TextArea) {
        self.jback.push(ta.cursor());
        self.jfwd.clear();
    }

    /// Ctrl-O — jump to an older position (jumplist back).
    fn jump_back(&mut self, ta: &mut TextArea) {
        if let Some(prev) = self.jback.pop() {
            self.jfwd.push(ta.cursor());
            jump(ta, prev);
        }
    }

    /// Ctrl-I / Tab — jump to a newer position (jumplist forward).
    fn jump_forward(&mut self, ta: &mut TextArea) {
        if let Some(next) = self.jfwd.pop() {
            self.jback.push(ta.cursor());
            jump(ta, next);
        }
    }

    /// Render the jumplist for `:jumps` (1-based row:col, like vim's line:col).
    fn format_jumps(&self) -> String {
        let fmt = |v: &[DataCursor]| {
            if v.is_empty() {
                "—".to_string()
            } else {
                v.iter()
                    .map(|DataCursor(r, c)| format!("{}:{}", r + 1, c + 1))
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        };
        format!(
            "jumps  back: {}  forward: {}",
            fmt(&self.jback),
            fmt(&self.jfwd)
        )
    }

    // The host decides what submitting or exiting actually means.
    fn ex_input(&mut self, key: &Input) -> Step {
        match key.key {
            Key::Esc => self.ex = None,
            Key::Enter => {
                let cmd = self.ex.take().unwrap_or_default();
                match cmd.as_str() {
                    // `:w` = write = submit, same as Enter (vi muscle memory).
                    "w" => return Step::Submit,
                    // `:wq`/`:x` = send, run to completion, then end+quit — but
                    // that combination is destructive, so confirm first.
                    "wq" | "x" => {
                        self.confirm = Some(Confirm::SubmitQuit);
                        return Step::Continue;
                    }
                    // `:wq!`/`:x!` — the `!` means "I'm sure": skip the confirm.
                    "wq!" | "x!" => return Step::SubmitQuit,
                    "q" | "q!" => return Step::Eof,
                    "jumps" => self.msg = Some(self.format_jumps()),
                    "help" | "h" => self.msg = Some(help_text(Edit::Vi)),
                    _ => {} // unknown command just cancels
                }
                return Step::Continue;
            }
            Key::Backspace => {
                if let Some(ex) = self.ex.as_mut() {
                    if ex.pop().is_none() {
                        self.ex = None; // backspaced past the `:`
                    }
                }
            }
            Key::Char(c) if !key.ctrl && !key.alt && !c.is_control() => {
                if let Some(ex) = self.ex.as_mut() {
                    ex.push(c);
                }
            }
            _ => {}
        }
        Step::Continue
    }

    /// Answer a pending `[y/N]` confirmation: `y`/`Y` commits the action,
    /// anything else (n/N/Esc/Enter/…) cancels back to NORMAL editing. The
    /// confirm is always cleared.
    fn confirm_input(&mut self, key: &Input, what: Confirm) -> Step {
        self.confirm = None;
        let yes = !key.ctrl && !key.alt && matches!(key.key, Key::Char('y' | 'Y'));
        match what {
            Confirm::SubmitQuit if yes => Step::SubmitQuit,
            Confirm::SubmitQuit => Step::Continue,
        }
    }

    pub(super) fn input(&mut self, key: Input, ta: &mut TextArea, multiline: bool) -> Step {
        self.hint = None;
        if let Some(what) = self.confirm {
            return self.confirm_input(&key, what);
        }
        if self.ex.is_some() {
            return self.ex_input(&key);
        }
        let ctrl = key.ctrl && !key.alt;
        match self.mode {
            Mode::Insert => {
                // i_CTRL-O: drop to NORMAL for exactly one command, then resume
                // INSERT. Unlike Esc it does NOT shift the cursor back a char.
                if ctrl && key.key == Key::Char('o') {
                    self.mode = Mode::Normal;
                    self.insert_normal = true;
                } else if key.key == Key::Esc {
                    self.mode = Mode::Normal;
                    step(ta, false);
                } else {
                    type_key(ta, key);
                }
                Step::Continue
            }
            Mode::Visual => self.visual(&key, ta),
            Mode::Normal => {
                // Esc in NORMAL cancels any incomplete command — a pending
                // operator (`d`/`c`/`y`), char-search (`f`…), `r`/`g`, or a
                // building count — and ends a one-shot i_CTRL-O so we stay in
                // NORMAL. Idle Esc is then a harmless no-op (extra presses just
                // confirm NORMAL), matching vim.
                if key.key == Key::Esc {
                    self.pending = Pending::None;
                    self.count = 0;
                    self.insert_normal = false;
                    return Step::Continue;
                }
                if ctrl && key.key == Key::Char('r') {
                    ta.redo();
                    return Step::Continue;
                }
                // Ctrl-O = jumplist back, Ctrl-I (Tab) = forward.
                if ctrl && key.key == Key::Char('o') {
                    self.jump_back(ta);
                    return Step::Continue;
                }
                if key.key == Key::Tab || (ctrl && key.key == Key::Char('i')) {
                    self.jump_forward(ta);
                    return Step::Continue;
                }
                if key.ctrl || key.alt {
                    return Step::Ignored;
                }
                let step = self.normal(&key, ta, multiline);
                // i_CTRL-O: once a full command has executed (no operator/count
                // still pending), return to INSERT.
                if self.insert_normal
                    && self.mode != Mode::Visual
                    && self.pending == Pending::None
                    && self.count == 0
                {
                    self.mode = Mode::Insert;
                    self.insert_normal = false;
                }
                step
            }
        }
    }
}
