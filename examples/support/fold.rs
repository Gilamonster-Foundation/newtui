//! The host owns titles and output text; the component owns folds and windows.
use super::Scenario;
use newtui::components::fold_list::{BarCell, FoldLimits, FoldList, FoldRow, FoldState};
use newtui::{Component, Flow, Key, Run, Tone, WidgetLine, WidgetOutput};

/// Body rows an expanded frame shows before it scrolls.
const WINDOW: usize = 6;
/// Body rows a collapsed frame previews.
const PREVIEW: usize = 2;

#[derive(Clone, Debug)]
pub struct FoldPreview {
    titles: Vec<String>,
    bodies: Vec<Vec<String>>,
    component: FoldList,
    live: Option<usize>,
    cancelled: bool,
}

impl Default for FoldPreview {
    fn default() -> Self {
        Self::new(Scenario::Normal)
    }
}

impl FoldPreview {
    pub fn new(scenario: Scenario) -> Self {
        let listing = |rows: usize| -> Vec<String> {
            (0..rows)
                .map(|row| format!("drwxr-xr-x  {:>2} staff  project-{row:02}", row % 7 + 2))
                .collect()
        };
        let mut finished: Vec<(String, Vec<String>)> = vec![
            ("run_command: ls -la".into(), listing(41)),
            (
                "run_command: git status --short".into(),
                vec![" M src/lib.rs".into(), "?? notes.md".into()],
            ),
            (
                "run_command: cargo build".into(),
                (1..=9)
                    .map(|step| format!("   Compiling crate-{step} v0.{step}.0"))
                    .collect(),
            ),
        ];
        let mut running = Some((
            "run_command: cargo test (running)".to_string(),
            (0..14)
                .map(|test| format!("test case_{test:02} ... ok"))
                .collect::<Vec<_>>(),
        ));
        match scenario {
            Scenario::Empty => {
                finished.clear();
                running = None;
            }
            Scenario::Error => {
                // Retention can expire a body. The frame stays; no row is invented.
                finished = vec![("run_command: make (output expired)".into(), vec![])];
                running = None;
            }
            Scenario::Long => {
                finished = (0..24)
                    .map(|item| {
                        (
                            format!("run_command: step {item} with a deliberately long host supplied title that is clipped"),
                            (0..30)
                                .map(|row| format!("step {item} output row {row}: a deliberately long host-owned ASCII line that remains available beyond the viewport"))
                                .collect(),
                        )
                    })
                    .collect();
                running = None;
            }
            Scenario::Normal | Scenario::Narrow => {}
        }
        let limits = FoldLimits {
            height: 0,
            window: WINDOW,
            preview: PREVIEW,
        };
        let mut component = FoldList::new(finished.iter().map(|(_, body)| body.len()), limits);
        let (mut titles, mut bodies): (Vec<_>, Vec<_>) = finished.into_iter().unzip();
        let live = running.map(|(title, body)| {
            titles.push(title);
            let item = component.push_live(body.len());
            bodies.push(body);
            item
        });
        Self {
            titles,
            bodies,
            component,
            live,
            cancelled: false,
        }
    }

    pub fn component(&self) -> &FoldList {
        &self.component
    }

    pub fn body(&self, item: usize) -> &[String] {
        &self.bodies[item]
    }

    /// Give the component the rows this host will actually draw.
    pub fn resize(&mut self, height: u16) {
        self.component.resize(FoldLimits {
            height: usize::from(height),
            window: WINDOW,
            preview: PREVIEW,
        });
    }

    /// `a` and `d` are HOST actions: new output arrives, then the command ends.
    pub fn handle(&mut self, key: Key) -> Flow {
        if self.cancelled {
            return Flow::Stay;
        }
        match (key, self.live) {
            (Key::Char('a'), Some(item)) => {
                let row = self.bodies[item].len();
                self.bodies[item].push(format!("test case_{row:02} ... ok"));
                self.component.set_rows(item, row + 1);
                return Flow::Stay;
            }
            (Key::Char('d'), Some(item)) => {
                self.titles[item] = "run_command: cargo test".into();
                self.component.finish(item);
                self.live = None;
                return Flow::Stay;
            }
            _ => {}
        }
        let flow = self.component.handle(key);
        if flow == Flow::Close(false) {
            self.cancelled = true;
        }
        flow
    }

    pub fn state_name(&self) -> &'static str {
        let selected = self.component.selected();
        match selected.and_then(|item| self.component.state(item)) {
            Some(FoldState::Plain) => "plain",
            Some(FoldState::Collapsed) => "collapsed",
            Some(FoldState::Expanded) => "expanded",
            None => "empty",
        }
    }

    /// Complete short status is outside the preview, even at zero/one cell.
    /// Displayed row numbers are one-based.
    pub fn status(&self) -> String {
        if self.cancelled {
            return "Esc cancelled\nNo host effect requested\nr resets the fixture".into();
        }
        let Some(item) = self.component.selected() else {
            return "No retained output\nNothing to select or unfold\nEsc cancels".into();
        };
        let rows = self.component.rows(item).unwrap_or(0);
        let window = self.component.window(item).unwrap_or(0..0);
        let shown = if window.is_empty() {
            "no rows".to_string()
        } else {
            format!("rows {}-{} of {rows}", window.start + 1, window.end)
        };
        let top = self.component.top();
        let total = self.component.total_rows();
        let height = self.component.limits().height;
        format!(
            "item {}/{} {} | {shown}\nlist rows {}-{} of {total}\n{}",
            item + 1,
            self.component.len(),
            self.state_name(),
            (top + 1).min(total),
            top.saturating_add(height).min(total),
            if self.live.is_some() {
                "a: new live row | d: command ends"
            } else {
                "all output finished"
            }
        )
    }

    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        let layout = self.component.layout();
        let list_bar = self.component.scrollbar();
        // The last column is the list's scrollbar. A frame's own bar sits two
        // columns in, so the two never read as one double-width bar.
        let text_width = width.saturating_sub(4);
        let mut lines = Vec::with_capacity(height);
        for y in 0..height {
            let mut cells = vec![(' ', Tone::Plain); width];
            let mut frame_bar = BarCell::None;
            let (text, tone) = match layout.get(y) {
                None if y == 0 && self.component.is_empty() => {
                    ("(no retained output)".to_string(), Tone::Muted)
                }
                None => (String::new(), Tone::Plain),
                Some(FoldRow::Header {
                    item,
                    selected,
                    state,
                }) => (
                    format!(
                        "{}{} {}  [{} rows]",
                        if *selected { '>' } else { ' ' },
                        match state {
                            FoldState::Plain => ' ',
                            FoldState::Collapsed => '+',
                            FoldState::Expanded => '-',
                        },
                        self.titles[*item],
                        self.bodies[*item].len(),
                    ),
                    if *selected { Tone::Label } else { Tone::Accent },
                ),
                Some(FoldRow::Body { item, line, bar }) => {
                    frame_bar = *bar;
                    (format!("   {}", self.bodies[*item][*line]), Tone::Context)
                }
                Some(FoldRow::Hint { hidden, .. }) => (
                    format!("   ... {hidden} more rows (Space unfolds)"),
                    Tone::Muted,
                ),
            };
            for (at, ch) in text.chars().take(text_width).enumerate() {
                cells[at] = (ch, tone);
            }
            if width >= 3 {
                cells[width - 3] = match frame_bar {
                    BarCell::None => (' ', Tone::Plain),
                    BarCell::Track => ('░', Tone::Muted),
                    BarCell::Thumb => ('█', Tone::Accent),
                };
            }
            if let (Some(thumb), Some(last)) = (&list_bar, cells.last_mut()) {
                *last = if thumb.contains(&y) {
                    ('█', Tone::Label)
                } else {
                    ('░', Tone::Muted)
                };
            }
            let mut runs: Vec<Run> = Vec::new();
            for (ch, tone) in cells {
                if let Some(run) = runs.last_mut().filter(|run| run.tone == tone) {
                    run.text.push(ch);
                } else {
                    runs.push(Run::new(ch.to_string(), tone));
                }
            }
            lines.push(WidgetLine::new(runs));
        }
        WidgetOutput::new(lines)
    }
}
