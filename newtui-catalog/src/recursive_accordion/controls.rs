//! The host gives the form a vertical layout and the document tabs a real
//! Markdown viewport. Neither editor writes to disk.
use super::{Frame, Key, Line, Rect, Simulation, Stylize, AQUA, BG, BLUE, GOLD, INK, PANEL, SUB};
use newtui::{
    components::{
        compound_picker::{
            Catalogs, CompoundAction, CompoundPicker, CompoundResult, CompoundSpec, FieldSpec,
            Selections,
        },
        dialer::DialerSpec,
        doc_tabs::Mode,
        picker::{PickerCatalog, PickerChoice, PickerSpec},
    },
    render_doc_tabs, Component, Flow, Tone,
};
use newtui_markdown::MarkdownTabs;
use ratatui::{style::Style, widgets::Paragraph};

pub struct Plan(CompoundPicker);

fn catalog(entries: &[(&str, &str)]) -> PickerCatalog {
    PickerCatalog::new(
        entries
            .iter()
            .map(|&(id, title)| PickerChoice::new(id, title)),
    )
    .unwrap()
}

impl Default for Plan {
    fn default() -> Self {
        Self::new(Selections::from([
            ("mode".into(), "canary".into()),
            ("traffic".into(), "10".into()),
            ("region".into(), "west".into()),
        ]))
    }
}

impl Plan {
    fn new(initial: Selections) -> Self {
        let spec = CompoundSpec::new(
            "release",
            "Rollout",
            vec![
                DialerSpec::new("mode", "Strategy", "modes").into(),
                FieldSpec::from(DialerSpec::new("traffic", "Traffic share", "shares"))
                    .visible_when("mode", "canary"),
                PickerSpec::new("region", "Region", "sites").into(),
            ],
        );
        let sources = Catalogs::from([
            (
                "modes".into(),
                catalog(&[("canary", "Canary"), ("full", "Full rollout")]),
            ),
            (
                "shares".into(),
                catalog(&[("5", "5%"), ("10", "10%"), ("25", "25%"), ("50", "50%")]),
            ),
            (
                "sites".into(),
                catalog(&[
                    ("west", "West coast"),
                    ("central", "Central"),
                    ("east", "East coast"),
                ]),
            ),
        ]);
        Self(CompoundPicker::new(spec, sources, initial).unwrap())
    }

    pub fn rows(&self) -> usize {
        self.0.view().rows.len() + 2
    }

    pub fn status(&self) -> String {
        let state = if self
            .0
            .draft()
            .iter()
            .any(|(k, v)| self.0.initial().get(k) != Some(v))
        {
            "Draft"
        } else {
            "Applied"
        };
        let region = self
            .0
            .picker("region")
            .unwrap()
            .candidate()
            .map_or("Select region", |p| &p.label);
        format!(
            "{state}   /   {region}   /   {}%",
            self.0.candidate_id("traffic").unwrap_or("100")
        )
    }

    pub fn key(&mut self, key: Key, sim: &mut Simulation) -> bool {
        if key == Key::Esc && self.0.actions().contains(&CompoundAction::Cancel) {
            return true;
        }
        self.0.handle(key);
        if let Some(CompoundResult::Accepted(values)) = self.0.result() {
            sim.share = values.get("traffic").map_or(100, |s| s.parse().unwrap());
            sim.site = values["region"].clone();
            let mut initial = self.0.initial().clone();
            initial.extend(values.clone());
            *self = Self::new(initial);
            return true;
        }
        false
    }

    pub fn guide(&self) -> (String, &'static str) {
        let field = self
            .0
            .view()
            .rows
            .into_iter()
            .find(|r| r.selected)
            .unwrap()
            .label;
        let hint = if self.0.active_path().last() == Some(&"region") {
            "Type to filter    ↑↓  choose    Tab  next    Enter  apply    Esc  close"
        } else {
            "← →  adjust    Tab  next field    Enter  apply to charts    Esc  keep draft"
        };
        (field, hint)
    }

    pub fn draw(&self, f: &mut Frame<'_>, area: Rect, skip: usize, entered: bool) {
        let view = self.0.view();
        let mut lines = vec![Line::default()];
        let count = if self.0.active("traffic") { 3 } else { 2 };
        for (index, row) in view.rows.iter().enumerate() {
            let current = entered && row.selected;
            let line = if index >= count {
                let text = format!("                 {:<3} {}", row.label, row.value);
                if row.label.starts_with('›') {
                    Line::from(text.fg(AQUA))
                } else {
                    Line::from(text.fg(SUB))
                }
            } else {
                let marker = if current { "›" } else { " " };
                let (value, hint) = match row.label.as_str() {
                    "Strategy" => (
                        format!(
                            "{}  {}",
                            if self.0.active("traffic") {
                                "● ○"
                            } else {
                                "○ ●"
                            },
                            row.value
                        ),
                        "Full rollout hides traffic share",
                    ),
                    "Traffic share" => {
                        let dial = self.0.dialer("traffic").unwrap();
                        let bars: String = (0..dial.stops().len())
                            .map(|n| {
                                if n < dial.position().unwrap_or_default() {
                                    '■'
                                } else {
                                    '□'
                                }
                            })
                            .collect();
                        (format!("{bars}  {}", row.value), "Canary traffic only")
                    }
                    _ => (format!("▾  {}", row.value), "Search by region"),
                };
                let mut line = Line::from(vec![
                    format!("{marker} {:<16}", row.label).fg(if current { AQUA } else { SUB }),
                    format!("{value:<23}")
                        .fg(if current { AQUA } else { INK })
                        .bold(),
                ]);
                if area.width >= 76 {
                    line.push_span(hint.fg(SUB));
                }
                if current {
                    line.bg(PANEL)
                } else {
                    line
                }
            };
            lines.push(line);
        }
        let selected = 1 + view
            .rows
            .iter()
            .position(|r| r.selected)
            .unwrap_or_default();
        let top = if entered {
            (selected + 1).saturating_sub(area.height.into())
        } else {
            skip
        };
        f.render_widget(Paragraph::new(lines).scroll((top as u16, 0)), area);
    }
}

const CHECKLIST: &str = r#"# Canary checklist

Start with **one region**. Compare the new build with the stable release.

1. Choose a traffic share and apply the rollout settings.
2. Watch the CPU heat map for sustained peaks.
3. Open the gateway and compare inbound and outbound traffic.

> If error rates climb, switch to the rollback tab.

## Before increasing traffic

- Check request latency against the baseline.
- Leave a note for the next operator.
"#;

const ROLLBACK: &str = r#"# Rollback procedure

**Pause promotion** and route requests back to the stable release.

- Confirm the gateway has drained.
- Check the error rate and CPU usage.
- Record a short handoff below.

## Shift notes

West coast is ready for a fresh canary.
"#;

pub struct Book(MarkdownTabs);

impl Default for Book {
    fn default() -> Self {
        let mut docs = MarkdownTabs::default();
        docs.open("check", "rollout.md", CHECKLIST);
        docs.open("rollback", "rollback.md", ROLLBACK);
        docs.handle(Key::BackTab);
        Self(docs)
    }
}

impl Book {
    pub fn status(&self) -> String {
        let t = self.0.tabs().active().unwrap();
        let mode = if t.mode == Mode::View {
            "Markdown"
        } else {
            "Editing"
        };
        format!(
            "{mode}   /   {}{}",
            t.title,
            if t.dirty { " *" } else { "" }
        )
    }

    pub fn guide(&self) -> (String, &'static str) {
        (
            self.0.tabs().active().unwrap().title.clone(),
            "Tab  switch docs    ↑↓  scroll / move    Ctrl+E  view / edit    Ctrl+S  save",
        )
    }

    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::Ctrl('s') => {
                self.0.save(|_, _| Ok::<_, ()>(())).unwrap();
                false
            }
            // Both documents stay available throughout this demo.
            Key::Ctrl('w') => false,
            _ => matches!(self.0.handle(key), Flow::Close(_)),
        }
    }

    pub fn draw(&mut self, f: &mut Frame<'_>, area: Rect, entered: bool) {
        let body = render_doc_tabs(f, area, self.0.tabs(), |tone| match tone {
            Tone::Accent => Style::default()
                .bg(if entered { AQUA } else { BLUE })
                .fg(BG)
                .bold(),
            Tone::Caution => Style::default().fg(GOLD),
            _ => Style::default().fg(SUB),
        });
        let t = self.0.tabs().active().unwrap();
        if !entered && t.mode == Mode::Edit {
            // Avoid placing an editor cursor in an unfocused child.
            f.render_widget(
                Paragraph::new(self.0.document(&t.id).unwrap().source()),
                body,
            );
        } else {
            self.0.draw_body(f, body);
        }
    }
}
