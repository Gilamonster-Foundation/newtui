use super::{Accordion, FoldRow, FoldState, Item};
use crate::{widget::fitted_line, Run, Tone, WidgetLine, WidgetOutput};

fn header(item: &Item, state: FoldState, selected: bool, width: usize, tone: Tone) -> WidgetLine {
    let fold = match state {
        FoldState::Expanded => "▾ ",
        FoldState::Collapsed => "▸ ",
        FoldState::Plain => "· ",
    };
    let label = if selected { Tone::Accent } else { Tone::Label };
    let mut runs = Vec::new();
    // At the smallest widths give the summary the last available cell.
    let mut room = width;
    if room >= 6 {
        runs.push(Run::new(if selected { "› " } else { "  " }, label));
        room -= 2;
    }
    if room >= 3 {
        runs.push(Run::new(fold, label));
        room -= 2;
    }
    let status = item.status.chars().count();
    let show_status = status > 0 && status.saturating_add(6) <= room;
    if show_status {
        room -= status;
    }
    let count = if state == FoldState::Collapsed {
        format!("  +{}", item.rows())
    } else {
        String::new()
    };
    let title = item.summary.chars().count();
    let pad = room.saturating_sub(title);
    runs.push(Run::new(
        item.summary
            .chars()
            .take(room.saturating_sub(usize::from(show_status)))
            .collect::<String>(),
        label,
    ));
    if !count.is_empty() && count.len() + 2 <= pad {
        runs.push(Run::new(&count, Tone::Muted));
    }
    if show_status {
        let used = runs.iter().map(|r| r.text.chars().count()).sum::<usize>();
        runs.push(Run::new(" ".repeat(width - status - used), Tone::Plain));
        runs.push(Run::new(&item.status, tone));
    }
    fitted_line(runs, width)
}

fn authored(view: &super::EntryWindow, row: usize, width: usize, line: WidgetLine) -> WidgetLine {
    let handle = |n: usize| format!("> +{n}");
    if view.disclosure_row() == Some(row) {
        let cells = line.runs.iter().map(|run| run.text.chars().count()).sum();
        if let Some(hint) = view.disclosure(width, cells, |n| handle(n).len()) {
            let mut shown = fitted_line(line.runs, hint.text_cells);
            shown
                .runs
                .push(Run::new(handle(hint.unread_rows), Tone::Accent));
            return fitted_line(shown.runs, width);
        }
    }
    fitted_line(line.runs, width)
}

impl Accordion {
    /// Draw only visible body rows. The host receives the occurrence, source
    /// row and available text width. Status content and palette are host choices.
    #[must_use]
    pub fn output(
        &self,
        width: usize,
        status: impl Fn(&Item) -> Tone,
        mut body: impl FnMut(&Item, usize, usize) -> WidgetLine,
    ) -> WidgetOutput {
        let mut lines = Vec::new();
        for row in self.layout() {
            match row {
                FoldRow::Header {
                    item,
                    selected,
                    state,
                } => {
                    let data = &self.items[item];
                    lines.push(header(data, state, selected, width, status(data)));
                }
                FoldRow::Body { item, line, .. } => {
                    if self.presentations[item].inline(&self.items[item]) {
                        let text = if width == 0 {
                            WidgetLine::plain("")
                        } else {
                            body(&self.items[item], line, width)
                        };
                        lines.push(authored(&self.project(item), line, width, text));
                        continue;
                    }
                    let indent = if width >= 10 {
                        "    │ "
                    } else if width >= 3 {
                        "│ "
                    } else {
                        ""
                    };
                    let mut runs = vec![Run::new(indent, Tone::Muted)];
                    let available = width - indent.chars().count();
                    if available > 0 {
                        runs.extend(body(&self.items[item], line, available).runs);
                    }
                    lines.push(fitted_line(runs, width));
                }
                FoldRow::Hint { .. } => {}
            }
        }
        lines.resize_with(self.spec.height, || WidgetLine::plain(" ".repeat(width)));
        WidgetOutput::new(lines)
    }

    /// Apply the frame's row budget and draw inside the assigned rectangle.
    #[cfg(feature = "ratatui")]
    pub fn draw(
        &mut self,
        frame: &mut ratatui::Frame<'_>,
        area: ratatui::layout::Rect,
        status: impl Fn(&Item) -> Tone,
        body: impl FnMut(&Item, usize, usize) -> WidgetLine,
        style: impl Fn(Tone) -> ratatui::style::Style,
    ) {
        self.resize(area.height.into(), self.spec.window);
        let output = self.output(area.width.into(), status, body);
        frame.render_widget(
            ratatui::widgets::Paragraph::new(crate::ratatui_lines(&output, style)),
            area,
        );
    }
}
