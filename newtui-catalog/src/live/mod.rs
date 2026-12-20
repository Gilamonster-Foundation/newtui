//! Live-session catalog example. The timed tour and the keyboard both drive
//! the same two scenes. User input stops scripted gestures, never the jobs.
mod definition;
mod fields;
mod keys;
mod pointer;
mod render;
mod scene;
mod story;
#[cfg(test)]
mod tests;
mod text;
#[cfg(test)]
mod walk;

use super::options::Theme;
pub use definition::Definition;
use definition::Pin;
use keys::Shortcut as S;
pub use keys::Shortcuts;
use newtui::{
    editor::Edit,
    interface::{Control, Slot},
    Key,
};
#[cfg(test)]
use ratatui::crossterm::event::KeyCode;
use ratatui::crossterm::event::KeyEvent;
use scene::{Focus, Scene};

const TOUR_SUBMIT: usize = 44;
const SESSION_END: usize = 124;
const DEPLOY_END: usize = 64;

pub(super) enum Response {
    Stay,
    Catalog,
    Quit,
}

pub(super) struct Demo {
    keys: Shortcuts,
    targets: pointer::Targets,
    fields: fields::Fields,
    current: Scene,
    other: Scene,
    theme: Theme,
    tour: bool,
    paused: bool,
    ascii: bool,
    guide: bool,
    narrow: bool,
}

#[cfg(test)]
fn snapshot(
    editor: &newtui::editor::Editor,
) -> (String, usize, Edit, Option<newtui::editor::Mode>) {
    (
        editor.text(),
        editor.cursor_byte(),
        editor.edit(),
        editor.mode(),
    )
}

impl Demo {
    pub(super) fn new(layout: Definition, theme: Theme) -> Self {
        let alternate = if layout.hosts() {
            Definition::session()
        } else {
            Definition::deployment()
        };
        Self {
            keys: Shortcuts::default(),
            targets: pointer::Targets::default(),
            fields: fields::Fields::default(),
            current: Scene::new(layout),
            other: Scene::new(alternate),
            theme,
            tour: true,
            paused: false,
            ascii: false,
            guide: false,
            narrow: false,
        }
    }

    pub(super) fn with_ascii(mut self, ascii: bool) -> Self {
        self.ascii = ascii;
        self
    }

    pub(super) fn with_keys(mut self, keys: Shortcuts) -> Self {
        self.keys = keys;
        self
    }

    pub(super) fn with_editor(mut self, preset: Edit) -> Self {
        self.current.editor.set_mode(preset);
        self.other.editor.set_mode(preset);
        self
    }

    pub(super) fn with_fields(mut self, open: bool) -> Self {
        self.fields.open = open;
        self
    }

    pub(super) fn paste(&mut self, text: &str) -> bool {
        if self.fields.active() && !self.guide {
            let editor = &mut self.fields.inputs[self.fields.selected];
            if editor.ex().is_some() || editor.confirming() {
                return false;
            }
            editor.insert(text);
            self.fields.notice = None;
            return true;
        }
        if self.guide
            || !self.current.accepts_input()
            || self.current.editor.ex().is_some()
            || self.current.editor.confirming()
        {
            return false;
        }
        self.tour = false;
        self.current.editor.insert(text);
        self.current.refresh();
        true
    }

    fn swap(&mut self) {
        std::mem::swap(&mut self.current, &mut self.other);
        self.current.size = self.other.size;
        self.current.measure();
    }

    fn restart(&mut self) {
        let size = self.current.size;
        let preset = self.current.editor.edit();
        self.current = Scene::new(self.current.def.clone());
        self.current.editor.set_mode(preset);
        self.current.size = size;
        self.current.measure();
        self.tour = true;
        self.paused = false;
    }

    pub(super) fn advance(&mut self, ticks: usize) -> bool {
        if ticks == 0 || self.paused || self.guide {
            return false;
        }
        if !self.tour {
            self.current.tick = self.current.tick.saturating_add(ticks).min(1_000_000_000);
            self.current.refresh();
            return true;
        }
        for _ in 0..ticks % (SESSION_END + DEPLOY_END) {
            self.current.tick += 1;
            self.current.refresh();
            let end = if self.current.def.hosts() {
                DEPLOY_END
            } else {
                SESSION_END
            };
            if self.current.tick == end {
                self.swap();
                self.restart();
            } else if self.current.def.hosts() {
                self.host_gesture();
            } else {
                self.session_gesture();
            }
        }
        true
    }

    fn session_gesture(&mut self) {
        let s = &mut self.current;
        match s.tick {
            30 => {
                s.first();
                s.key(Key::Right);
            }
            31..=35 => s.key(Key::Down),
            41 => {
                s.key(Key::Left);
                s.key(Key::Esc);
            }
            TOUR_SUBMIT => {
                s.editor.insert(story::PROMPT);
                s.key(Key::Enter);
            }
            49 => {
                s.first();
                s.key(Key::Tab);
                s.key(Key::Right);
            }
            56 => {
                s.key(Key::Left);
                s.key(Key::End);
                s.key(Key::Esc);
            }
            57..=60 => {
                let end = (s.tick - 56) * 7;
                s.editor
                    .insert(&story::DRAFT[s.editor.text().len()..end.min(story::DRAFT.len())]);
            }
            61 => {
                s.editor.set_cursor_byte("Also check the ".len());
            }
            63 => {
                s.first();
                s.key(Key::Right);
            }
            91 => s.key(Key::End),
            95 => s.key(Key::Esc),
            _ => {}
        }
    }

    fn host_gesture(&mut self) {
        let s = &mut self.current;
        match s.tick {
            10 => {
                s.first();
                s.key(Key::Tab);
                s.key(Key::Tab);
                s.key(Key::Right);
            }
            16 => s.key(Key::Char('i')),
            19 | 22 | 25 => s.key(Key::Down),
            39 => s.key(Key::Esc),
            43 => {
                s.key(Key::End);
                s.key(Key::Esc);
            }
            49..=51 => {
                s.key(Key::Char(['a', 'm', 's'][s.tick - 49]));
            }
            59 => s.key(Key::Ctrl('u')),
            _ => {}
        }
    }

    pub(super) fn handle(&mut self, event: KeyEvent) -> Response {
        let Some(action) = self.keys.resolve(
            event,
            !self.guide && (self.fields.active() || self.current.focus() == Focus::Input),
        ) else {
            if !self.guide && Shortcuts::preset_key(event) {
                if self.fields.active() {
                    self.fields
                        .apply(newtui::editor::Command::Key(event.into()));
                } else if self.current.accepts_input() {
                    self.tour = false;
                    self.current
                        .preset(newtui::editor::Command::Key(event.into()));
                }
            }
            return Response::Stay;
        };
        self.action(action)
    }

    fn action(&mut self, action: S) -> Response {
        if self.guide && matches!(action, S::Browse(Key::Esc) | S::Help) {
            self.guide = false;
            return Response::Stay;
        }
        match action {
            S::Quit => return Response::Quit,
            S::Catalog => return Response::Catalog,
            S::Fields => {
                self.guide = false;
                self.fields.open = !self.fields.open;
                self.fields.blurred = false;
            }
            S::Mode => {
                if self.fields.active() {
                    fields::cycle(&mut self.fields.inputs[self.fields.selected]);
                    self.fields.notice = None;
                } else if self.current.focus() == Focus::Input {
                    fields::cycle(&mut self.current.editor);
                    self.current.notice = Some(fields::label(&self.current.editor).into());
                }
            }
            S::Switch => {
                self.tour = false;
                self.swap();
            }
            S::Theme => self.theme = self.theme.next(),
            S::Replay => {
                self.guide = false;
                self.restart();
            }
            S::Pause => self.paused = !self.paused,
            S::Banner => self.current.def.tune(Slot::Header, |control| {
                if let Control::Status { pin, .. } = control {
                    *pin = if *pin == Pin::Scroll {
                        Pin::OnReach
                    } else {
                        Pin::Scroll
                    };
                }
            }),
            S::Spill => self.current.def.tune(Slot::Body, |control| {
                if let Control::Accordion { policy, .. } = control {
                    policy.window_percent = match policy.window_percent {
                        25 => 40,
                        40 => 60,
                        _ => 25,
                    };
                }
            }),
            S::Preview => self.current.def.tune(Slot::Body, |control| {
                if let Control::Accordion { policy, .. } = control {
                    policy.preview_rows = if policy.preview_rows == 0 { 3 } else { 0 };
                }
            }),
            S::Ascii => self.ascii = !self.ascii,
            S::Help => self.guide = true,
            S::Width => self.narrow = !self.narrow,
            S::Edit(key) if self.fields.active() && !self.guide => {
                self.fields.key(key);
                return Response::Stay;
            }
            S::Browse(key) | S::Edit(key) => {
                if self.guide
                    || (!self.current.ready()
                        && self.current.focus() == Focus::Input
                        && !matches!(key, Key::Tab | Key::BackTab))
                {
                    return Response::Stay;
                }
                self.tour = false;
                self.current.key(key);
                return Response::Stay;
            }
        }
        self.current.measure();
        Response::Stay
    }

    fn caption(&self) -> String {
        let s = &self.current;
        let label = |a| self.keys.label(a);
        let back = label(S::Browse(Key::Esc));
        let latest = label(S::Browse(Key::End));
        if !self.tour && s.focus() == Focus::Input {
            if let Some(status) = s.edit_status(&self.keys) {
                return status;
            }
        }
        if !self.tour {
            let up = label(S::Browse(Key::Up));
            let down = label(S::Browse(Key::Down));
            let toggle = label(S::Browse(Key::Enter));
            let history = label(S::Edit(Key::Tab));
            let clear = label(S::Edit(Key::Ctrl('u')));
            return match s.focus() {
                Focus::History if s.history().focused_child().is_some() =>
                    format!("Results    {up}/{down} select a check    {back} return to host"),
                Focus::History => format!("History    {up}/{down} scroll    {toggle} fold    {latest} latest    {back} editor"),
                Focus::Plan if s.progress() == 3 =>
                    format!("Plan    {toggle} fold    {} dismiss    {back} editor", label(S::Browse(Key::Char('d')))),
                Focus::Plan => format!("Plan    {toggle} fold    {back} editor"),
                Focus::Input if s.def.hosts() =>
                    format!("Type to filter hosts    {clear} clear    {history} inspect    {} enter table", label(S::Browse(Key::Char('i')))),
                Focus::Input =>
                    format!("{} send locally    {history} history    {} plan    {clear} clear",
                        label(S::Edit(Key::Enter)), label(S::Edit(Key::BackTab))),
            };
        }
        self.tour_caption(&back, &latest)
    }

    fn tour_caption(&self, back: &str, latest: &str) -> String {
        let s = &self.current;
        if s.size.0 < 68 {
            if s.def.hosts() {
                return match s.tick {
                    0..=9 => "A filter replaces the prompt.",
                    10..=15 => "Open the failed host.",
                    16..=38 => "Virginia streams during inspection.",
                    39..=48 => return format!("{back} returns. {latest} follows the stream."),
                    _ => "Filter the hosts by name.",
                }
                .to_owned();
            }
            return match s.tick {
                0..=24 => "The editor stays at the bottom.",
                25..=29 => "Ready. The editor unlocks.",
                30..=40 => "Leave startup on line 6.",
                41..=48 => "Preview a long request.",
                49..=55 => "Read the full request.",
                56..=62 => "Edit a draft while two jobs run.",
                63..=75 => "Back on startup line 6. Draft intact.",
                76..=90 => "Second job done. Still on line 6.",
                91..=104 => return format!("{latest} follows. {back} returns to the draft."),
                _ => "Plan complete. The draft is intact.",
            }
            .to_owned();
        }
        if s.def.hosts() {
            return match s.tick {
                0..=9 => "Same layout engine, new data. A filter replaces the prompt.",
                10..=15 => "Amsterdam failed. Open the host to see its checks.",
                16..=38 => "Inside the results table, Virginia keeps streaming.",
                39..=48 => {
                    return format!("{back} returns to the host. {latest} follows live output.")
                }
                _ => "Filter by host name without stopping the rollout.",
            }
            .to_owned();
        }
        match s.tick {
            0..=11 => "Input stays at the bottom while the session starts.",
            12..=24 => "The startup handle stays put as new lines scroll beneath it.",
            25..=29 => "Ready. Startup folds to one row and the editor unlocks.",
            30..=40 => "Reopen startup and leave the reader on line 6.",
            41..=48 => "A long prompt keeps its first three lines in view.",
            49..=55 => "Open the preview to read the full request.",
            56..=62 => "Two jobs are running. Put the cursor in the middle of a draft.",
            63..=75 => "Back on startup line 6. The draft stays put.",
            76..=90 => "The second job finished first. The plan advances independently.",
            91..=104 => {
                return format!("{latest} follows the latest job. {back} returns to the draft.")
            }
            _ => "The completed plan folds above the draft. Next up, deployment.",
        }
        .to_owned()
    }
}
