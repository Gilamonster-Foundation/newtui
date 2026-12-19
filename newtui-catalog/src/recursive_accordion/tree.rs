//! Each level owns its own Accordion. Child state lives as long as the tree,
//! including while its parent is folded or outside the viewport.
use super::{
    charts::{Chart, Simulation},
    controls::{Book, Plan},
    Frame, Key, Line, Rect, Stylize, AQUA, BG, BLUE, INK, PANEL, SUB,
};
use newtui::components::{
    accordion::{Accordion, AccordionSpec, Action, Item},
    fold_list::{FoldRow, FoldState},
};
use ratatui::{style::Color, widgets::Block};

pub struct Group {
    list: Accordion,
    sections: Vec<Section>,
}

struct Section(&'static str, Body);

enum Body {
    Nested(Group),
    Controls(Box<Plan>),
    Runbook(Book),
    Graph(Chart),
}

impl Group {
    pub fn dashboard() -> Self {
        use Body::*;
        let rollout = Self::new(vec![
            Section("Rollout settings", Controls(Box::default())),
            Section("Runbook", Runbook(Book::default())),
        ]);
        let gateway = Self::new(vec![
            Section("Inbound", Graph(Chart::Inbound)),
            Section("Outbound", Graph(Chart::Outbound)),
        ]);
        let telemetry = Self::new(vec![
            Section("CPU heat map", Graph(Chart::Cores)),
            Section("Gateway traffic", Nested(gateway)),
        ]);
        Self::new(vec![
            Section("Deployment", Nested(rollout)),
            Section("Telemetry", Nested(telemetry)),
        ])
    }

    fn new(sections: Vec<Section>) -> Self {
        let spec = AccordionSpec {
            follow_latest: false,
            ..AccordionSpec::new(0, 0)
        };
        Self {
            list: Accordion::new(spec, []).unwrap(),
            sections,
        }
    }

    // Cap each nested viewport before giving its parent the row count. An
    // entered group then owns its own scroll position, even on short screens.
    pub fn measure(&mut self, height: usize, sim: &Simulation) -> usize {
        let cap = height.saturating_sub(1);
        let mut items = vec![];
        for Section(name, body) in &mut self.sections {
            let (rows, status) = match body {
                Body::Nested(group) => {
                    let rows = group.measure(cap, sim);
                    let open = group
                        .list
                        .items()
                        .iter()
                        .filter(|item| group.list.reading(&item.id).unwrap().expanded)
                        .count();
                    (rows, format!("{open} / {} open", group.sections.len()))
                }
                Body::Runbook(book) => (13, book.status()),
                Body::Controls(plan) => (plan.rows(), plan.status()),
                Body::Graph(chart) => (chart.rows(), chart.status(sim)),
            };
            let item = Item::new(name, name, &status).active(true);
            items.push(if matches!(body, Body::Graph(_)) {
                item.detail(name, rows.min(cap))
            } else {
                item.child(name, rows.min(cap))
            });
        }
        self.list.resize(height, cap);
        self.list.refresh(items).unwrap();
        self.list.total_rows().min(height)
    }

    pub fn at_header(&self) -> bool {
        self.list.focused_child().is_none()
    }

    // Escape belongs to the deepest focused body first. Only a child that
    // actually leaves its scope releases its parent's focus.
    pub fn key(&mut self, key: Key, sim: &mut Simulation) -> bool {
        if let Some(id) = self.list.focused_child() {
            let Section(_, body) = self.sections.iter_mut().find(|s| s.0 == id).unwrap();
            let leave = match body {
                Body::Nested(group) => group.key(key, sim),
                Body::Controls(plan) => plan.key(key, sim),
                Body::Runbook(book) => book.key(key),
                Body::Graph(_) => unreachable!("graphs are read-only"),
            };
            if leave {
                self.list.dispatch(Key::Esc);
            }
            return false;
        }
        match key {
            Key::Char('p') => sim.paused = !sim.paused,
            Key::Char('i') => {
                self.list.dispatch(Key::Right);
                self.list.dispatch(key);
            }
            _ => return self.list.dispatch(key) == Action::Leave,
        }
        false
    }

    pub fn guide(&self) -> (String, &'static str) {
        let id = self.list.selected_id().unwrap_or_default();
        let Some(Section(_, body)) = self.sections.iter().find(|s| s.0 == id) else {
            return ("Overview".into(), "Tab  select a section");
        };
        if self.at_header() {
            let hint = if matches!(body, Body::Graph(_)) {
                "↑↓ or Tab  move    Enter  show / hide    p  freeze or resume the charts"
            } else {
                "↑↓ or Tab  move    Enter  show / hide    i  enter    ← →  fold / unfold"
            };
            return (id.into(), hint);
        }
        let (target, hint) = match body {
            Body::Nested(group) => group.guide(),
            Body::Controls(plan) => plan.guide(),
            Body::Runbook(book) => book.guide(),
            Body::Graph(_) => unreachable!(),
        };
        (format!("{id}  ›  {target}"), hint)
    }

    pub fn draw(
        &mut self,
        f: &mut Frame<'_>,
        area: Rect,
        skip: usize,
        focused: bool,
        sim: &Simulation,
    ) {
        if area.is_empty() {
            return;
        }
        let rows = self.list.layout();
        let mut visible = rows.iter().skip(skip).take(area.height.into()).peekable();
        let mut y = area.y;
        while let Some(row) = visible.next() {
            let mut rect = Rect::new(area.x, y, area.width, 1);
            match *row {
                FoldRow::Header {
                    item,
                    selected,
                    state,
                } => {
                    let on_path = focused && selected;
                    let active = on_path && self.at_header();
                    let data = &self.list.items()[item];
                    let marker = if state == FoldState::Expanded {
                        " ▾  "
                    } else {
                        " ▸  "
                    };
                    let (bg, fg, label) = if active {
                        (AQUA, BG, BG)
                    } else if on_path {
                        (Color::Rgb(26, 64, 77), AQUA, INK)
                    } else {
                        (PANEL, BLUE, INK)
                    };
                    f.render_widget(Block::default().bg(bg), rect);
                    f.render_widget(
                        Line::from(vec![marker.fg(fg), data.summary.as_str().fg(label).bold()]),
                        rect,
                    );
                    if data.summary.len() + data.status.len() + 10 < area.width.into() {
                        f.render_widget(
                            Line::from(format!("{}  ", data.status))
                                .fg(if active { BG } else { SUB })
                                .right_aligned(),
                            rect,
                        );
                    }
                }
                FoldRow::Body { item, line, .. } => {
                    while matches!(visible.peek(),Some(FoldRow::Body{item:i,..}) if *i==item) {
                        visible.next();
                        rect.height += 1;
                    }
                    let Section(id, body) = &mut self.sections[item];
                    let entered = focused && self.list.focused_child() == Some(*id);
                    let rail = if entered {
                        AQUA
                    } else {
                        Color::Rgb(54, 78, 106)
                    };
                    for row in rect.rows() {
                        f.render_widget(" │".fg(rail), row);
                    }
                    let inset = 3.min(area.width);
                    rect.x += inset;
                    rect.width -= inset;
                    if !rect.is_empty() {
                        match body {
                            Body::Nested(group) => group.draw(f, rect, line, entered, sim),
                            Body::Controls(plan) => plan.draw(f, rect, line, entered),
                            Body::Runbook(book) => book.draw(f, rect, entered),
                            Body::Graph(graph) => graph.draw(f, rect, line, sim),
                        }
                    }
                }
                FoldRow::Hint { .. } => unreachable!("no preview rows"),
            }
            y += rect.height;
        }
    }
}
