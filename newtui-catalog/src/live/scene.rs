//! Application state. Occurrences and explicit folds belong to Accordion.
//! The host retains text and maps a reader's source byte through each rewrap.
use super::{
    definition::{Definition, Input, Pin},
    story::{self, Entry, Kind, RESULTS, STEPS},
    text::{locate, wrap, Editor, Row},
};
use newtui::{
    components::accordion::{Accordion, AccordionSpec, Action, Item},
    Key,
};
use std::{collections::BTreeMap, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Input,
    History,
    Plan,
}

pub struct Scene {
    pub def: Definition,
    pub tick: usize,
    pub editor: Editor,
    pub focus: Focus,
    pub history: Accordion,
    pub plan: Accordion,
    pub entries: Vec<Entry>,
    pub result: usize,
    pub dismissed: bool,
    pub anchors: BTreeMap<String, usize>,
    pub show_top: bool,
    pub size: (usize, usize),
    prompts: Vec<String>,
    started: Option<usize>,
}

impl Scene {
    pub fn new(def: Definition) -> Self {
        let empty = |h, w| Accordion::new(AccordionSpec::new(h, w), []).unwrap();
        let mut scene = Self {
            def,
            tick: 0,
            editor: Editor::default(),
            focus: Focus::Input,
            history: empty(20, 7),
            plan: empty(4, 3),
            entries: vec![],
            result: 0,
            dismissed: false,
            anchors: BTreeMap::new(),
            show_top: false,
            size: (80, 24),
            prompts: vec![],
            started: None,
        };
        scene.refresh();
        scene
    }
    pub fn ready(&self) -> bool {
        self.def.hosts() || self.tick >= story::READY
    }
    pub fn progress(&self) -> usize {
        story::progress(self.elapsed())
    }
    pub fn has_plan(&self) -> bool {
        self.def.above_input.is_some() && self.started.is_some() && !self.dismissed
    }
    pub fn plan_open(&self) -> bool {
        self.plan.reading("steps").is_some_and(|r| r.expanded)
    }
    fn elapsed(&self) -> Option<usize> {
        self.started.map(|start| self.tick - start)
    }

    pub fn refresh(&mut self) {
        self.entries = if self.def.hosts() {
            story::hosts(self.tick, &self.editor.text)
        } else {
            story::events(self.tick, &self.prompts, self.elapsed())
        };
        self.history
            .refresh(self.entries.iter().map(|e| e.item.clone()))
            .expect("unique fixture occurrences");
        if self.has_plan() {
            let n = self.progress();
            self.plan
                .refresh([Item::new("steps", "Plan", &format!("{n} of 3 done"))
                    .active(n < STEPS.len())
                    .detail("steps", STEPS.len())])
                .unwrap();
        }
    }

    pub fn submit(&mut self) {
        if !self.ready() || self.editor.text.trim().is_empty() {
            return;
        }
        if self.def.input == Input::Draft {
            self.prompts.push(std::mem::take(&mut self.editor).text);
            self.started.get_or_insert(self.tick);
            self.refresh();
            self.history.dispatch(Key::End);
        } else {
            self.focus = Focus::History;
            self.first();
        }
        self.show_top = false;
    }

    pub fn first(&mut self) {
        for _ in 0..self.entries.len() {
            self.history.dispatch(Key::BackTab);
        }
    }

    pub fn key(&mut self, key: Key) {
        match self.focus {
            Focus::Input => match key {
                Key::BackTab if self.has_plan() => self.focus = Focus::Plan,
                Key::Tab | Key::BackTab | Key::Up | Key::PageUp => {
                    self.focus = Focus::History;
                    if self.history.following() {
                        self.history.dispatch(Key::End);
                    }
                }
                Key::Enter => self.submit(),
                _ if self.ready() => {
                    self.editor.edit(key);
                    if self.def.hosts() {
                        self.refresh();
                    }
                }
                _ => {}
            },
            Focus::Plan => match key {
                Key::Esc | Key::Tab => self.focus = Focus::Input,
                Key::BackTab => self.focus = Focus::History,
                Key::Char('d') if self.progress() == STEPS.len() => {
                    self.dismissed = true;
                    self.focus = Focus::Input;
                }
                _ => {
                    self.plan.dispatch(key);
                }
            },
            Focus::History => self.browse(key),
        }
    }

    fn browse(&mut self, key: Key) {
        if self.history.focused_child().is_some() {
            if let Action::Child { key, .. } = self.history.dispatch(key) {
                self.result = match key {
                    Key::Down | Key::PageDown => (self.result + 1).min(RESULTS.len() - 1),
                    Key::Up | Key::PageUp => self.result.saturating_sub(1),
                    Key::Home => 0,
                    Key::End => RESULTS.len() - 1,
                    _ => self.result,
                };
            }
            return;
        }
        let selected = self.history.selected_id().unwrap_or_default().to_owned();
        match key {
            Key::Esc => self.focus = Focus::Input,
            Key::Home => {
                self.first();
                self.show_top = true;
            }
            Key::End => {
                self.show_top = false;
                self.history.dispatch(Key::End);
                if let Some(id) = self.history.selected_id() {
                    if self
                        .entries
                        .iter()
                        .any(|e| e.item.id == id && e.item.active)
                    {
                        self.anchors.remove(id);
                    }
                }
            }
            Key::Tab if self.entries.last().is_none_or(|e| e.item.id == selected) => {
                self.focus = if self.has_plan() {
                    Focus::Plan
                } else {
                    Focus::Input
                };
            }
            Key::BackTab if self.entries.first().is_none_or(|e| e.item.id == selected) => {
                self.focus = Focus::Input
            }
            Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                let down = matches!(key, Key::Down | Key::PageDown);
                let page = matches!(key, Key::PageDown | Key::PageUp);
                if !self.scroll(&selected, down, page) {
                    self.history
                        .dispatch(if down { Key::Tab } else { Key::BackTab });
                    if down {
                        self.show_top = false;
                    }
                }
            }
            _ => {
                if key == Key::Tab {
                    self.show_top = false;
                }
                self.history.dispatch(key);
            }
        }
    }

    fn scroll(&mut self, id: &str, down: bool, page: bool) -> bool {
        let Some(entry) = self.entries.iter().find(|e| e.item.id == id) else {
            return false;
        };
        let frame = self.frame();
        let part = self.part(entry, &frame);
        if !part.open || entry.kind == Kind::Table {
            return false;
        }
        let amount = if page { part.range.len().max(1) } else { 1 };
        let top = part.range.start;
        let next = if down {
            (top + amount).min(part.rows.len() - part.range.len())
        } else {
            top.saturating_sub(amount)
        };
        if top == next {
            return false;
        }
        let byte = part.rows[next].start;
        self.anchors.insert(id.to_owned(), byte);
        self.history.dispatch(Key::Right);
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameSize {
    pub banner: usize,
    pub body: usize,
    pub plan: usize,
    pub editor: usize,
    pub editor_top: usize,
    pub help: usize,
    pub width: usize,
    pub cap: usize,
}

pub struct Part<'a> {
    pub rows: Vec<Row<'a>>,
    pub range: Range<usize>,
    pub open: bool,
    pub header: bool,
}

impl Part<'_> {
    pub fn height(&self) -> usize {
        usize::from(self.header) + self.range.len()
    }
}

impl Scene {
    pub fn frame(&self) -> FrameSize {
        let (width, height) = self.size;
        let help = match height {
            0..=5 => 0,
            6..=12 => 1,
            _ => 2,
        };
        let available = height - help;
        use newtui::layout::{
            frame::{Anchor, Editor as MeasuredEditor, Frame},
            Rect,
        };
        let lines = wrap(&self.editor.text, width.saturating_sub(6));
        let rest = available.saturating_sub(lines.len().clamp(1, 3));
        // Let a growing launch spill displace the masthead. The same feed
        // reaches that point earlier in a smaller pane. Home revisits it.
        let initial = self.started.is_none()
            && (!self.ready() || (self.def.hosts() && self.editor.text.is_empty()));
        let launch_cap =
            rest.saturating_sub(5) * usize::from(self.def.history.window_percent) / 100;
        let launch_rows = self
            .entries
            .iter()
            .filter(|e| e.item.active)
            .map(|e| wrap(&e.body, width.saturating_sub(10)).len())
            .sum::<usize>();
        let at_start = self.show_top || (initial && launch_rows < launch_cap);
        let frame = Frame {
            banner: if rest >= 12 && width >= 45 { 5 } else { 1 },
            pin: match self.def.banner {
                Pin::OnReach => newtui::interface::Pin::OnReach,
                Pin::Scroll => newtui::interface::Pin::Scroll,
            },
            body: Some(launch_rows),
            accessory: if !self.has_plan() {
                0
            } else if self.plan_open() {
                1 + STEPS.len()
            } else {
                1
            },
            editor: Some(MeasuredEditor {
                rows: lines.len(),
                max_rows: 3,
                cursor: locate(&lines, self.editor.cursor),
            }),
        };
        let area = Rect {
            width: u16::try_from(width).unwrap_or(u16::MAX),
            height: u16::try_from(available).unwrap_or(u16::MAX),
            ..Rect::default()
        };
        let projection = frame.project(
            area,
            if at_start {
                Anchor::Flow(0)
            } else {
                Anchor::Body(0)
            },
        );
        let body = usize::from(projection.body.area.height);
        let banner = usize::from(projection.banner.area.height);
        let editor = usize::from(projection.editor.area.height);
        let plan = usize::from(projection.accessory.area.height);
        let cap = (body * usize::from(self.def.history.window_percent) / 100)
            .max(2)
            .min(body)
            .saturating_sub(1);
        FrameSize {
            banner,
            body,
            plan,
            editor,
            editor_top: projection.editor.rows.start,
            help,
            width,
            cap,
        }
    }

    pub fn part<'a>(&self, e: &'a Entry, frame: &FrameSize) -> Part<'a> {
        let id = &e.item.id;
        let open = self.history.reading(id).is_some_and(|r| r.expanded);
        let header = matches!(e.kind, Kind::Job | Kind::Table);
        let width = frame.width.saturating_sub(if header { 10 } else { 5 });
        let rows = wrap(&e.body, width);
        let count = if e.kind == Kind::Table {
            RESULTS.len()
        } else {
            rows.len()
        };
        let preview = usize::from(self.def.history.preview_rows);
        let len = match e.kind {
            Kind::Job | Kind::Table if !open => 0,
            Kind::Job | Kind::Table => frame.cap,
            Kind::Prompt if !open && preview > 0 => preview.min(frame.body.max(1)),
            _ => frame.body.max(1),
        }
        .min(count);
        let max = count - len;
        let top = if e.kind == Kind::Table {
            self.result.saturating_sub(len.saturating_sub(1)).min(max)
        } else if open {
            self.anchors
                .get(id)
                .map_or(if e.item.active { max } else { 0 }, |byte| {
                    locate(&rows, *byte).min(max)
                })
        } else {
            0
        };
        Part {
            rows,
            range: top..top + len,
            open,
            header,
        }
    }
}
