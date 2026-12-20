//! Live-session catalog example. The timed tour and the keyboard both drive
//! the same two scenes. User input stops scripted gestures, never the jobs.
mod definition;
mod render;
mod scene;
mod story;
#[cfg(test)]
mod tests;
mod text;
#[cfg(test)]
mod walk;

use super::{map_key, options::Theme};
pub use definition::Definition;
use definition::Pin;
use newtui::{
    interface::{Control, Slot},
    Key,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use scene::{Focus, Scene};

const TOUR_SUBMIT: usize = 44;
const SESSION_END: usize = 124;
const DEPLOY_END: usize = 64;

pub(super) struct Demo {
    current: Scene,
    other: Scene,
    theme: Theme,
    tour: bool,
    paused: bool,
    ascii: bool,
    guide: bool,
    narrow: bool,
}

impl Demo {
    pub(super) fn new(layout: Definition, theme: Theme) -> Self {
        let alternate = if layout.hosts() {
            Definition::session()
        } else {
            Definition::deployment()
        };
        Self {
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

    fn swap(&mut self) {
        std::mem::swap(&mut self.current, &mut self.other);
        self.current.size = self.other.size;
        self.current.measure();
    }

    fn restart(&mut self) {
        let size = self.current.size;
        self.current = Scene::new(self.current.def.clone());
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
                    .insert(&story::DRAFT[s.editor.text.len()..end.min(story::DRAFT.len())]);
            }
            61 => s.editor.cursor = "Also check the ".len(),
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

    pub(super) fn handle(&mut self, event: KeyEvent) {
        use KeyCode::*;
        if self.guide && matches!(event.code, Esc | F(10)) {
            self.guide = false;
            return;
        }
        match event.code {
            F(2) => {
                self.tour = false;
                self.swap();
            }
            F(3) => self.theme = self.theme.next(),
            F(4) => {
                self.guide = false;
                self.restart();
            }
            F(5) => self.paused = !self.paused,
            F(6) => self.current.def.tune(Slot::Header, |control| {
                if let Control::Status { pin, .. } = control {
                    *pin = if *pin == Pin::Scroll {
                        Pin::OnReach
                    } else {
                        Pin::Scroll
                    };
                }
            }),
            F(7) => self.current.def.tune(Slot::Body, |control| {
                if let Control::Accordion { policy, .. } = control {
                    policy.window_percent = match policy.window_percent {
                        25 => 40,
                        40 => 60,
                        _ => 25,
                    };
                }
            }),
            F(8) => self.current.def.tune(Slot::Body, |control| {
                if let Control::Accordion { policy, .. } = control {
                    policy.preview_rows = if policy.preview_rows == 0 { 3 } else { 0 };
                }
            }),
            F(9) => self.ascii = !self.ascii,
            F(10) => self.guide = true,
            F(11) => self.narrow = !self.narrow,
            _ if self.guide => {}
            _ => {
                let key = if event.code == Delete {
                    Key::Ctrl('d')
                } else {
                    map_key(event).unwrap_or(Key::Other)
                };
                if key == Key::Other {
                    return;
                }
                if !self.current.ready()
                    && self.current.focus() == Focus::Input
                    && !matches!(key, Key::Tab | Key::BackTab | Key::Up | Key::PageUp)
                {
                    return;
                }
                self.tour = false;
                self.current.key(key);
                return;
            }
        }
        self.current.measure();
    }

    fn caption(&self) -> &'static str {
        let s = &self.current;
        if s.size.0 < 68 && self.tour {
            if s.def.hosts() {
                return match s.tick {
                    0..=9 => "A filter replaces the prompt.",
                    10..=15 => "Open the failed host.",
                    16..=38 => "Virginia streams during inspection.",
                    39..=48 => "Esc returns. End follows the stream.",
                    _ => "Filter the hosts by name.",
                };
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
                91..=104 => "End follows. Esc returns to the draft.",
                _ => "Plan complete. The draft is intact.",
            };
        }
        if !self.tour {
            return match s.focus() {
                Focus::History if s.history().focused_child().is_some() => {
                    "Results    Up/Down select a check    Esc return to host"
                }
                Focus::History => {
                    "History    Up/Down scroll    Enter fold    End latest    Esc editor"
                }
                Focus::Plan if s.progress() == 3 => "Plan    Enter fold    d dismiss    Esc editor",
                Focus::Plan => "Plan    Enter fold    Esc editor",
                Focus::Input if s.def.hosts() => {
                    "Type to filter hosts    Ctrl+U clear    Tab inspect    i enter table"
                }
                Focus::Input => {
                    "Enter send locally    Tab history    Shift+Tab plan    Ctrl+U clear"
                }
            };
        }
        if s.def.hosts() {
            return match s.tick {
                0..=9 => "Same layout engine, new data. A filter replaces the prompt.",
                10..=15 => "Amsterdam failed. Open the host to see its checks.",
                16..=38 => "Inside the results table, Virginia keeps streaming.",
                39..=48 => "Esc returns to the host. End follows live output.",
                _ => "Filter by host name without stopping the rollout.",
            };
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
            91..=104 => "End follows the latest job. Esc returns to the draft.",
            _ => "The completed plan folds above the draft. Next up, deployment.",
        }
    }
}
