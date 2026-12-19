use super::{CompoundAction, CompoundPicker, CompoundResult, Control};
use crate::components::picker::{picker_row, PickerField};
use crate::{
    declared_glyph_or_replacement, Component, Fingerprint, Flow, Key, Row, Run, Tone, View,
    WidgetLine, WidgetOutput,
};

impl CompoundPicker {
    fn footer(&self, width: usize) -> String {
        if let Some(result) = &self.result {
            return match result {
                CompoundResult::Accepted(_) => "Accepted",
                CompoundResult::Cancelled => "Cancelled",
            }
            .into();
        }
        let Some(i) = self.focus else {
            return "Esc cancel".into();
        };
        let escape = match self.escape() {
            CompoundAction::Collapse => "Esc collapse",
            CompoundAction::LeaveGroup => "Esc back",
            _ => "Esc cancel",
        };
        let label = |j: usize| self.plan.nodes[j].field.label();
        let next = label(self.next(false).unwrap_or(i));
        let prev = label(self.next(true).unwrap_or(i));
        let (edit, enter) = match &self.states[i].control {
            Control::Group => ("", "open"),
            Control::Picker(_) => ("↑↓ browse  ", if self.valid() { "apply" } else { "review" }),
            Control::Dialer(_) => ("←→ adjust  ", if self.valid() { "apply" } else { "review" }),
        };
        let long = format!("{edit}Tab {next}  Shift+Tab {prev}  Enter {enter}  {escape}");
        if long.chars().count() <= width {
            return long;
        }
        let short = format!("Tab {next}  Enter {enter}  {escape}");
        if short.chars().count() <= width {
            return short;
        }
        format!("{escape}  Tab {next}")
    }

    fn group_summary(&self, i: usize) -> String {
        let arrow = if self.open_group(i) { "▾" } else { "▸" };
        format!("{} {arrow}", self.plan.nodes[i].field.label())
    }

    /// Render a single anchored menu with its sibling summaries. Narrow
    /// rectangles stack the summaries above the same menu.
    #[must_use]
    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        let visible: Vec<_> = self.visible().collect();
        let focus = visible
            .iter()
            .position(|&i| Some(i) == self.focus)
            .unwrap_or(usize::MAX);
        let summaries: Vec<_> = visible
            .iter()
            .map(|&i| match &self.states[i].control {
                Control::Picker(_) => String::new(),
                Control::Dialer(d) => d.summary(width.saturating_sub(2)),
                Control::Group => self.group_summary(i),
            })
            .collect();
        let fields: Vec<_> = visible
            .iter()
            .zip(&summaries)
            .map(|(&i, text)| match &self.states[i].control {
                Control::Picker(p) => PickerField::Picker(p),
                Control::Dialer(d) => PickerField::Summary {
                    text,
                    width: d.preferred_width() - 2,
                },
                Control::Group => PickerField::Summary {
                    text,
                    width: text.chars().count(),
                },
            })
            .collect();
        let problem = self.problem().filter(|p| {
            self.result.is_none()
                && !self.focus.is_some_and(|i| {
                    self.plan.nodes[i].field.id() == p.field
                        && self.states[i].source.is_some()
                        && matches!(self.states[i].control, Control::Picker(_))
                })
        });
        let warn = problem.is_some() && height >= 3;
        let mut out = picker_row(
            &fields,
            focus,
            width,
            height - usize::from(warn),
            &self.footer(width),
        );
        if let Some(error) = problem {
            if height > 0 && (warn || fields.is_empty()) {
                let text: String = error
                    .to_string()
                    .chars()
                    .take(width)
                    .map(declared_glyph_or_replacement)
                    .collect();
                let line =
                    WidgetLine::new(vec![Run::new(format!("{text:<width$}"), Tone::Caution)]);
                if warn {
                    out.lines.insert(height - 2, line);
                } else {
                    out.lines[0] = line;
                }
            }
        }
        out
    }

    /// The same bounded cells without styling.
    #[must_use]
    pub fn plain_text(&self, width: usize, height: usize) -> String {
        self.output(width, height)
            .lines
            .iter()
            .map(WidgetLine::text)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Component for CompoundPicker {
    fn handle(&mut self, key: Key) -> Flow {
        self.input(key)
    }

    fn view(&self) -> View {
        let mut view = View::titled(&self.plan.label).footer(self.footer(usize::MAX));
        if self.focus.is_none() {
            view.footer = format!("No active fields  {}", view.footer);
            return view;
        }
        for i in self.visible() {
            let field = &self.plan.nodes[i].field;
            let mut row = match &self.states[i].control {
                Control::Picker(p) => {
                    Row::new(field.label(), p.candidate().map_or("—", |c| &c.label))
                }
                Control::Dialer(d) => {
                    Row::new(field.label(), d.candidate().map_or("—", |c| &c.label))
                }
                Control::Group => Row::new(
                    field.label(),
                    if self.open_group(i) { "open" } else { "closed" },
                ),
            };
            row.selected = self.focus == Some(i);
            row.adjustable =
                matches!(&self.states[i].control,Control::Dialer(d) if d.can_left()||d.can_right());
            view.rows.push(row);
        }
        if let Some(problem) = self.problem() {
            view.rows.push(Row::new(problem.field, problem.reason));
        }
        if let Some(i) = self.focus {
            if let Control::Picker(p) = &self.states[i].control {
                if p.expanded() {
                    for mut row in p.view().rows.into_iter().skip(1) {
                        if row.selected {
                            row.label.insert(0, '›');
                            row.selected = false;
                        }
                        view.rows.push(row);
                    }
                }
            }
        }
        view
    }

    fn fingerprint(&self) -> Fingerprint {
        let children = self
            .states
            .iter()
            .map(|s| match &s.control {
                Control::Picker(p) => p.fingerprint(),
                Control::Dialer(d) => d.fingerprint(),
                Control::Group => Fingerprint::of("group"),
            })
            .collect();
        let mut fp = Fingerprint::compound(self.view(), children)
            .and(&self.plan.root)
            .and(self.focus.unwrap_or(usize::MAX));
        for (node, state) in self.plan.nodes.iter().zip(&self.states) {
            let field = &node.field;
            fp = fp
                .and(field.id())
                .and(field.label())
                .and(node.parent.unwrap_or(usize::MAX))
                .and(state.active)
                .and(state.source.is_some())
                .and(state.source.as_deref().unwrap_or_default());
            for c in [&field.visible_when, &field.enabled_when] {
                fp = fp.and(c.is_some());
                if let Some(c) = c {
                    fp = fp.and(&c.field).and(&c.equals);
                }
            }
            fp = fp.and(field.source_by.is_some());
            if let Some(by) = &field.source_by {
                fp = fp.and(&by.field).and(by.cases.len());
                for (id, name) in &by.cases {
                    fp = fp.and(id).and(name);
                }
            }
        }
        // Inactive catalogs can become reachable after the next edit.
        for (name, catalog) in &self.catalogs {
            fp = catalog.include_in(fp.and(name));
        }
        fp
    }
}
