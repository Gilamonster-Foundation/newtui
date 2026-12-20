//! Terminal face for the same measured rows used for keyboard navigation.
mod fields;

use super::{
    definition::Pin,
    keys::{Shortcut as S, Shortcuts},
    pointer::{Target, Targets},
    scene::{Focus, FrameSize, Part, Scene},
    story::{Entry, Kind, RESULTS, STEPS},
    text::{clip, locate, wrap},
    Demo, Theme,
};
use content_addressable::ContentAddressable;
use newtui::Key;
use ratatui::{
    layout::Rect,
    style::{Color, Stylize},
    text::{Line, Span},
    widgets::Block,
    Frame,
};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
struct Paint {
    base: Color,
    panel: Color,
    focus: Color,
    body: Color,
    muted: Color,
    accent: Color,
    user: Color,
    hot: Color,
    bad: Color,
    band: Color,
    ascii: bool,
}
impl Paint {
    fn new(theme: Theme, ascii: bool) -> Self {
        use Color::Rgb as rgb;
        match theme {
            Theme::Dark => Self {
                base: rgb(13, 21, 33),
                panel: rgb(24, 37, 54),
                focus: rgb(29, 58, 72),
                band: rgb(37, 38, 65),
                body: rgb(225, 235, 247),
                muted: rgb(149, 169, 190),
                accent: rgb(92, 230, 200),
                user: rgb(192, 175, 255),
                hot: rgb(255, 203, 116),
                bad: rgb(255, 133, 138),
                ascii,
            },
            Theme::Light => Self {
                base: rgb(248, 250, 252),
                panel: rgb(229, 235, 243),
                focus: rgb(200, 234, 237),
                band: rgb(237, 231, 255),
                body: rgb(24, 38, 62),
                muted: rgb(65, 85, 110),
                accent: rgb(0, 102, 86),
                user: rgb(89, 51, 158),
                hot: rgb(137, 73, 0),
                bad: rgb(164, 27, 52),
                ascii,
            },
        }
    }
    fn symbol(self, unicode: &'static str, ascii: &'static str) -> &'static str {
        if self.ascii {
            ascii
        } else {
            unicode
        }
    }
    fn fold(self, open: bool) -> &'static str {
        if open {
            self.symbol("▾", "v")
        } else {
            self.symbol("▸", ">")
        }
    }
}

struct Canvas<'a, 'b> {
    f: &'a mut Frame<'b>,
    keys: &'a Shortcuts,
    inactive: bool,
    targets: &'a mut Targets,
    area: Rect,
    p: Paint,
}
impl Canvas<'_, '_> {
    fn width(&self) -> usize {
        usize::from(self.area.width)
    }
    fn line(&mut self, y: usize, bg: Color, left: Vec<Span<'_>>, right: Span<'_>) {
        if y >= self.area.height as usize {
            return;
        }
        let rect = Rect::new(self.area.x, self.area.y + y as u16, self.area.width, 1);
        self.f
            .render_widget(Block::default().bg(bg).fg(self.p.body), rect);
        let reserve = if right.width() + 12 <= self.width() {
            right.width()
        } else {
            0
        };
        self.f.render_widget(
            Line::from(left),
            Rect {
                width: rect.width - reserve as u16,
                ..rect
            },
        );
        if reserve > 0 {
            self.f
                .render_widget(Line::from(right).right_aligned(), rect);
        }
    }
    fn plain(&mut self, y: usize, bg: Color, spans: Vec<Span<'_>>) {
        self.line(y, bg, spans, Span::default());
    }
}

impl Demo {
    pub(crate) fn draw(&mut self, f: &mut Frame<'_>) {
        let p = Paint::new(self.theme, self.ascii);
        let mut area = f.area();
        let mut targets = Targets::default();
        f.render_widget(Block::default().bg(p.base).fg(p.body), area);
        if self.fields.open && !self.guide {
            let wide = area.width >= 96;
            let width = if wide {
                (area.width / 2).min(64)
            } else {
                area.width
            };
            if !wide {
                self.fields.blurred = false;
            }
            let form_area = Rect::new(area.right() - width, area.y, width, area.height);
            f.render_widget(
                fields::Form {
                    fields: &mut self.fields,
                    targets: &mut targets,
                    keys: &self.keys,
                    paint: p,
                },
                form_area,
            );
            if !wide {
                self.targets = targets;
                return;
            }
            area.width -= width + 1;
        }
        let inspect = !self.fields.open
            && self.tour
            && area.width >= 90
            && area.height >= 26
            && if self.current.def.hosts() {
                (26..39).contains(&self.current.tick)
            } else {
                (69..83).contains(&self.current.tick)
            };
        let mut panel = None;
        if !self.guide && !self.fields.open && (self.narrow || inspect) && area.width > 44 {
            if area.width >= 88 {
                panel = Some(Rect::new(area.x + 46, area.y, area.width - 46, area.height));
            } else {
                area.x += (area.width - 44) / 2;
            }
            area.width = 44;
        }
        targets.scene = area;
        let mut c = Canvas {
            f,
            area,
            p,
            keys: &self.keys,
            inactive: self.fields.active(),
            targets: &mut targets,
        };
        self.current.size = (c.width(), usize::from(area.height));
        self.current.measure();
        let size = self.current.frame();
        self.transport(&mut c, size);
        if self.guide {
            self.guide_view(&mut c, size.help);
            targets.add(
                Rect::new(area.x, area.y + size.help as u16, area.width, 1),
                Target::Action(S::Help),
            );
            self.targets = targets;
            return;
        }
        let s = &self.current;
        let mut y = size.help;
        s.banner(&mut c, y, size.banner);
        y += size.banner;
        s.body(&mut c, y, size);
        y += size.body;
        s.plan_view(&mut c, y, size.plan);
        y += size.plan;
        s.input(&mut c, y, size.editor, size.editor_top);
        if let Some(rect) = panel {
            c.area = rect;
            self.inspect_view(&mut c, size);
        }
        self.targets = targets;
    }

    fn inspect_view(&self, c: &mut Canvas<'_, '_>, size: FrameSize) {
        let p = c.p;
        let s = &self.current;
        c.line(
            0,
            p.panel,
            vec!["  Layout".fg(p.accent).bold()],
            " 44 columns  ".fg(p.muted),
        );
        c.plain(
            1,
            p.panel,
            vec![format!(
                "  {} pause   {} keys   {} width",
                self.keys.label(S::Pause),
                self.keys.label(S::Help),
                self.keys.label(S::Width)
            )
            .fg(p.body)],
        );
        c.plain(3, p.base, vec!["  Bindings and policies".fg(p.hot).bold()]);
        for (i, line) in s.def.outline().into_iter().enumerate() {
            c.plain(4 + i, p.base, vec![format!("  {line}").fg(p.body)]);
        }
        let target = s.history().selected_id().unwrap_or("none");
        let position = if s.history().focused_child().is_some() {
            format!("Check {} / {}", s.result() + 1, RESULTS.len())
        } else if let Some(e) = s.entries.iter().find(|e| e.item.id == target) {
            let part = s.part(e, &size);
            if !part.open {
                "Folded".into()
            } else if part.range.is_empty() {
                "No rows visible".into()
            } else if e.kind == Kind::Table {
                "Results".into()
            } else {
                format!(
                    "Line {} / {}",
                    part.rows[part.range.start].line + 1,
                    part.rows.last().unwrap().line + 1
                )
            }
        } else {
            String::from("Empty")
        };
        c.plain(14, p.base, vec!["  Reading position".fg(p.hot).bold()]);
        let text = s.editor.text();
        let cursor = text[..s.editor.cursor_byte()].chars().count();
        for (i, (label, value)) in [
            ("Entry", target.to_owned()),
            ("Anchor", position),
            (
                "Editor",
                format!("{cursor} / {} characters", text.chars().count()),
            ),
            ("History", format!("{} rows", size.body)),
            ("Spill", format!("{} rows + handle", size.cap)),
        ]
        .into_iter()
        .enumerate()
        {
            c.plain(
                15 + i,
                p.base,
                vec![format!("  {label:<13}").fg(p.muted), value.fg(p.accent)],
            );
        }
        c.plain(
            21,
            p.panel,
            vec![format!(
                "  {} banner   {} spill   {} preview",
                self.keys.label(S::Banner),
                self.keys.label(S::Spill),
                self.keys.label(S::Preview)
            )
            .fg(p.body)],
        );
    }

    fn transport(&self, c: &mut Canvas<'_, '_>, size: FrameSize) {
        if size.help == 0 {
            return;
        }
        let p = c.p;
        let mode = if self.guide {
            " KEYS "
        } else if self.paused {
            " PAUSED "
        } else if self.tour {
            " TOUR "
        } else {
            " MANUAL "
        };
        let label = if self.current.def.hosts() {
            "Deployment"
        } else {
            "Session"
        };
        let action = if self.paused { "play" } else { "pause" };
        let switch = self.keys.label(S::Switch);
        let play = self.keys.label(S::Pause);
        let help = self.keys.label(S::Help);
        let quit = self.keys.label(S::Quit);
        let quit = if quit == "Ctrl+c" { "^C" } else { &quit };
        let fields = self.keys.label(S::Fields);
        let mut keys = format!(" {help} keys ");
        for candidate in [
            format!(" {switch} swap  {help} keys "),
            format!(" {fields} fields  {help} keys "),
            format!(" {switch} swap  {play} {action}  {fields} fields  {help} keys "),
            format!(
                " {switch} switch   {} replay   {play} {action}   {fields} fields   {help} keys   {quit} quit ",
                self.keys.label(S::Replay)
            ),
        ] {
            let reserve = if c.width() >= 89 { 33 } else { 20 };
            if candidate.width() + reserve <= c.width() {
                keys = candidate;
            }
        }
        if keys.width() + 12 <= c.width() {
            let bar = Rect::new(
                c.area.right() - keys.width() as u16,
                c.area.y,
                keys.width() as u16,
                1,
            );
            c.targets.shortcuts(
                bar,
                &keys,
                &[
                    ("switch", S::Switch),
                    ("swap", S::Switch),
                    ("replay", S::Replay),
                    (action, S::Pause),
                    ("fields", S::Fields),
                    ("keys", S::Help),
                    ("quit", S::Quit),
                ],
            );
        }
        let title = if c.width() >= 89 {
            format!("  NewtUI   /   {label}   ")
        } else {
            format!(" {label} ")
        };
        c.line(
            0,
            p.panel,
            vec![
                mode.fg(p.base)
                    .bg(if self.paused { p.hot } else { p.accent })
                    .bold(),
                title.as_str().fg(p.body).bold(),
                if c.width() >= mode.len() + title.len() + keys.len() + 7 {
                    "offline"
                } else {
                    ""
                }
                .fg(p.muted),
            ],
            keys.fg(p.muted),
        );
        if size.help > 1 {
            let policy = if self.current.def.pin() == Pin::Scroll {
                "scroll"
            } else {
                "sticky"
            };
            let details = if size.width >= 90 {
                format!(
                    " {policy}   {}% spill ",
                    self.current.def.policy().window_percent
                )
            } else {
                String::new()
            };
            c.line(
                1,
                p.panel,
                vec!["  ".into(), self.caption().fg(p.hot)],
                details.fg(p.muted),
            );
        }
    }

    fn guide_view(&self, c: &mut Canvas<'_, '_>, top: usize) {
        let p = c.p;
        let def = &self.current.def;
        let label = |a| self.keys.label(a);
        let browse = |k| label(S::Browse(k));
        let edit = |k| label(S::Edit(k));
        let pair = |a, b| format!("{}/{}", browse(a), browse(b));
        let bindings = [
            (label(S::Switch), "Switch session / deployment"),
            (label(S::Fields), "Open or close the editor form"),
            (label(S::Mode), "Cycle the focused editor preset"),
            (label(S::Theme), "Light / dark colors"),
            (label(S::Replay), "Restart the tour"),
            (label(S::Pause), "Pause / resume the clock"),
            (label(S::Banner), "Sticky / scroll-away status"),
            (label(S::Spill), "Spill size   25% / 40% / 60%"),
            (label(S::Preview), "Preview / show all"),
            (label(S::Ascii), "ASCII / Unicode"),
            (label(S::Width), "Inspect layout / full width"),
            (pair(Key::Tab, Key::BackTab), "Next / previous entry"),
            (pair(Key::Up, Key::Down), "Scroll the selected entry"),
            (browse(Key::Enter), "Fold or open an entry"),
            (browse(Key::Char('i')), "Enter a host table"),
            (pair(Key::Home, Key::End), "First / latest activity"),
            (browse(Key::Esc), "Back one level"),
            (edit(Key::Tab), "Inspect history from the editor"),
            (edit(Key::BackTab), "Visit the plan"),
            (edit(Key::Enter), "Submit input"),
            (edit(Key::Ctrl('u')), "Clear the input"),
            (label(S::Catalog), "Open widget catalog"),
            (label(S::Quit), "Quit"),
        ];
        let col = bindings
            .iter()
            .map(|(key, _)| key.width())
            .max()
            .unwrap_or_default()
            .max(10)
            + 2;
        c.plain(
            top,
            p.focus,
            vec![
                "  Keyboard    ".fg(p.accent).bold(),
                format!("{} to return", browse(Key::Esc)).fg(p.body),
            ],
        );
        for (i, (key, action)) in bindings.iter().enumerate() {
            c.plain(
                top + i + 1,
                p.base,
                vec![format!("  {key:<col$}").fg(p.hot), (*action).fg(p.body)],
            );
        }
        let y = top + bindings.len() + 2;
        c.plain(
            y,
            p.focus,
            vec![
                "  Active layout    ".fg(p.accent).bold(),
                "Bindings and policies".fg(p.muted),
            ],
        );
        for (i, line) in def.outline().into_iter().enumerate() {
            c.plain(y + 1 + i, p.base, vec![format!("  {line}").fg(p.body)]);
        }
        c.plain(
            y + 10,
            p.base,
            vec![format!("  {}", def.bound().definition().content_id().unwrap()).fg(p.muted)],
        );
    }
}

impl Scene {
    fn banner(&self, c: &mut Canvas<'_, '_>, y: usize, height: usize) {
        if height == 0 {
            return;
        }
        let p = c.p;
        let hosts = self.def.hosts();
        let title = if hosts { "ROLLOUT" } else { "NEWT" };
        let project = if hosts {
            "gateway   /   v2.8.4"
        } else {
            "orchard / gateway    main"
        };
        let jobs = self.entries.iter().filter(|e| e.item.active).count();
        let (status, ink) = if hosts {
            ("1 failed    1 live".to_string(), p.bad)
        } else if !self.ready() {
            ("Starting".into(), p.hot)
        } else if jobs > 0 {
            (format!("{jobs} running"), p.hot)
        } else {
            ("Ready".into(), p.accent)
        };
        let badge = format!(" {} {status}  ", p.symbol("●", "*")).fg(ink).bold();
        if height == 1 {
            c.line(
                y,
                p.base,
                vec![
                    format!("  {title}    ").fg(p.accent).bold(),
                    if c.width() >= 50 {
                        project
                    } else if c.width() >= 32 {
                        "gateway"
                    } else {
                        ""
                    }
                    .fg(p.muted),
                ],
                badge,
            );
        } else {
            let logo = if hosts {
                ["   ┌─┬─┐  ", "   ├─┼─┤  ", "   └─┴─┘  "]
            } else {
                [
                    "   ▛▖▌▛▀▘▌ ▌▀▛▀   ",
                    "   ▌▝▌▛▀ ▌▖▌ ▌    ",
                    "   ▘ ▘▀▀▘▝▝▘ ▘    ",
                ]
            };
            let mark = |i| {
                if p.ascii {
                    if i == 1 {
                        format!("  {title:<14}  ")
                    } else {
                        "                  ".into()
                    }
                } else {
                    String::from(logo[i])
                }
            };
            c.plain(
                y + 1,
                p.base,
                vec![
                    mark(0).fg(p.accent),
                    if hosts {
                        "Canary rollout"
                    } else {
                        "Live session"
                    }
                    .fg(p.body)
                    .bold(),
                ],
            );
            c.line(
                y + 2,
                p.base,
                vec![mark(1).fg(p.accent), project.fg(p.body)],
                badge,
            );
            c.plain(
                y + 3,
                p.base,
                vec![
                    mark(2).fg(p.accent),
                    if hosts {
                        "Seven hosts   /   health probes"
                    } else {
                        "Local simulator   /   read only"
                    }
                    .fg(p.muted),
                ],
            );
        }
    }

    fn body(&self, c: &mut Canvas<'_, '_>, y: usize, size: FrameSize) {
        if size.body == 0 {
            return;
        }
        if self.entries.is_empty() {
            c.plain(
                y,
                c.p.base,
                vec![format!(
                    "  No matching hosts. {} clears the filter.",
                    c.keys.label(S::Edit(Key::Ctrl('u')))
                )
                .fg(c.p.muted)],
            );
            return;
        }
        // One hit-test map and one drawing order, including partial rows
        // at both edges. No second scroll calculation in the renderer.
        use newtui::components::fold_list::FoldRow;
        let history = self.history();
        let mut parts = std::collections::BTreeMap::new();
        for (dy, row) in history.layout().into_iter().take(size.body).enumerate() {
            let (item, line) = match row {
                FoldRow::Header { item, .. } => (item, None),
                FoldRow::Body { item, line, .. } => (item, Some(line)),
                FoldRow::Hint { .. } => continue,
            };
            let entry = &self.entries[item];
            let part = parts.entry(item).or_insert_with(|| self.part(entry, &size));
            let offset = line.map_or(0, |i| i - part.range.start + usize::from(part.header));
            let focus =
                self.focus() == Focus::History && history.selected_id() == Some(&entry.item.id);
            self.entry_line(c, y + dy, entry, part, offset, focus);
        }
    }

    fn entry_line(
        &self,
        c: &mut Canvas<'_, '_>,
        y: usize,
        e: &Entry,
        part: &Part<'_>,
        row: usize,
        focus: bool,
    ) {
        let p = c.p;
        let item = &e.item;
        if part.header && row == 0 {
            let color = if item.active {
                p.hot
            } else if e.kind == Kind::Table || item.status.contains("failures") {
                p.bad
            } else {
                p.accent
            };
            let mut right = item.status.clone();
            if part.open && !part.range.is_empty() && e.kind == Kind::Job {
                let a = part.rows[part.range.start].line + 1;
                let b = part.rows[part.range.end - 1].line + 1;
                let n = part.rows.last().unwrap().line + 1;
                if a > 1 || b < n {
                    right = format!("{a}-{b} / {n}");
                }
            } else if e.kind == Kind::Table && part.open {
                right = if self.history().focused_child().is_some() {
                    format!("{}  return", c.keys.label(S::Browse(Key::Esc)))
                } else {
                    format!(
                        "{}  inspect checks",
                        c.keys.label(S::Browse(Key::Char('i')))
                    )
                };
            }
            let bullet = if focus { p.symbol("›", "*") } else { " " };
            c.line(
                y,
                if focus { p.focus } else { p.panel },
                vec![
                    format!(" {bullet} {}  ", p.fold(part.open)).fg(if focus {
                        p.accent
                    } else {
                        p.muted
                    }),
                    item.summary.as_str().fg(p.body).bold(),
                ],
                format!("  {right}  ").fg(color),
            );
            return;
        }
        let i = part.range.start + row - usize::from(part.header);
        if e.kind == Kind::Table {
            let (name, result, value) = RESULTS[i];
            let active = self.history().focused_child().is_some() && i == self.result();
            let color = if i >= 3 { p.bad } else { p.accent };
            let marker = if active { p.symbol("›", ">") } else { " " };
            let name_width = if c.width() >= 48 { 18 } else { 15 };
            let latency = if c.width() >= 44 {
                format!("{value}  ")
            } else {
                String::new()
            };
            c.line(
                y,
                if active { p.focus } else { p.base },
                vec![
                    format!("   {marker}  {name:<name_width$}").fg(p.body),
                    result.fg(color),
                ],
                latency.fg(p.muted),
            );
            return;
        }
        let line = part.rows[i];
        if e.kind == Kind::Job {
            let num = if i == 0 || part.rows[i - 1].line != line.line {
                format!("{:02}", line.line + 1)
            } else {
                "  ".into()
            };
            let shade = if line.text.contains("503") {
                p.bad
            } else if focus && row == 1 {
                p.accent
            } else {
                p.body
            };
            c.plain(
                y,
                p.base,
                vec![
                    format!("   {} {num}  ", p.symbol("│", "|")).fg(p.muted),
                    line.text.fg(shade),
                ],
            );
        } else {
            let user = e.kind == Kind::Prompt;
            let shade = if user { p.user } else { p.accent };
            let bg = if focus {
                p.focus
            } else if user {
                p.band
            } else {
                p.base
            };
            let marker = if row != 0 {
                p.symbol("│", "|")
            } else if user {
                p.symbol("›", ">")
            } else {
                p.symbol("◆", "*")
            };
            let available = c.width().saturating_sub(4);
            let handle = |more| format!("  {} {more} more ", p.fold(false));
            let disclosure = self
                .history()
                .entry_window(&item.id)
                .and_then(|window| {
                    window.disclosure(available, line.text.width(), |n| handle(n).width())
                })
                .filter(|d| d.row == i);
            let (cells, hint) = disclosure.map_or((available, String::new()), |d| {
                (d.text_cells, handle(d.unread_rows))
            });
            let text = clip(line.text, cells);
            c.line(
                y,
                bg,
                vec![format!("  {marker} ").fg(shade).bold(), text.fg(p.body)],
                hint.fg(shade).bold(),
            );
        }
    }

    fn plan_view(&self, c: &mut Canvas<'_, '_>, y: usize, height: usize) {
        if height == 0 {
            return;
        }
        let p = c.p;
        let done = self.progress();
        let focus = self.focus() == Focus::Plan;
        let bg = if focus { p.focus } else { p.panel };
        let progress = (0..STEPS.len())
            .map(|i| {
                if i < done {
                    p.symbol("━━", "==")
                } else {
                    p.symbol("──", "--")
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        c.line(
            y,
            bg,
            vec![
                format!("   {}  Plan    ", p.fold(self.plan_open()))
                    .fg(p.accent)
                    .bold(),
                progress.fg(p.accent),
            ],
            format!(" {done} of 3 done  ").fg(p.body),
        );
        let range = self
            .plan()
            .and_then(|p| p.window("steps"))
            .unwrap_or_default();
        for (dy, i) in range.take(height - 1).enumerate() {
            let step = &STEPS[i];
            let (mark, color) = if i < done {
                (p.symbol("✓", "x"), p.accent)
            } else if i == done {
                (p.symbol("●", "*"), p.hot)
            } else {
                (p.symbol("○", "o"), p.muted)
            };
            c.plain(
                y + 1 + dy,
                bg,
                vec![
                    format!("      {mark}  ").fg(color),
                    (*step).fg(if i == done { p.body } else { p.muted }),
                ],
            );
        }
    }

    fn input(&self, c: &mut Canvas<'_, '_>, y: usize, height: usize, first: usize) {
        if height == 0 {
            return;
        }
        let p = c.p;
        let text = self.editor.text();
        let cursor = self.editor.cursor_byte();
        let selection = self.editor.selection_bytes();
        let enabled = self.ready();
        let focused = self.focus() == Focus::Input && enabled && !c.inactive;
        let rows = wrap(&text, c.width().saturating_sub(6));
        let caret = locate(&rows, cursor);
        let hint = if !enabled {
            "Starting...    input disabled"
        } else if self.def.hosts() {
            "Filter hosts"
        } else {
            "Write a prompt"
        };
        for (i, row) in rows.iter().enumerate().skip(first).take(height) {
            let marker = if i > 0 {
                " "
            } else if self.def.hosts() {
                "/"
            } else {
                p.symbol("›", ">")
            };
            let mut spans = vec![format!("  {marker} ")
                .fg(if enabled { p.accent } else { p.muted })
                .bold()];
            if text.is_empty() {
                spans.push(hint.fg(p.muted));
            } else if i == caret && !focused {
                let (a, b) = row.text.split_at(cursor - row.start);
                spans.extend([a.fg(p.body), p.symbol("▏", "|").fg(p.hot), b.fg(p.body)]);
            } else if let Some(range) = &selection {
                let start = range.start.saturating_sub(row.start).min(row.text.len());
                let end = range.end.saturating_sub(row.start).min(row.text.len());
                spans.extend([
                    row.text[..start].fg(p.body),
                    row.text[start..end].bg(p.accent).fg(p.base),
                    row.text[end..].fg(p.body),
                ]);
            } else {
                spans.push(row.text.fg(p.body));
            }
            c.plain(
                y + i - first,
                if focused { p.focus } else { p.panel },
                spans,
            );
            if focused && caret == i && c.width() > 4 {
                let x = 4 + row.text[..cursor - row.start].width();
                c.f.set_cursor_position((
                    c.area.x + x.min(c.width() - 1) as u16,
                    c.area.y + (y + i - first) as u16,
                ));
            }
        }
    }
}
