use super::{fitted_line, Run, Tone, WidgetOutput};
use crate::components::doc_tabs::{DocTabs, Mode, Tab};

fn flags(tab: &Tab) -> Vec<Run> {
    let mut runs = vec![];
    if tab.dirty {
        runs.push(Run::new("*", Tone::Caution));
    }
    if tab.stale {
        runs.push(Run::new("!", Tone::Critical));
    }
    runs
}

fn mode(tab: &Tab) -> &'static str {
    match tab.mode {
        Mode::Edit => "E",
        Mode::View => "V",
    }
}

fn cell(tab: &Tab, index: usize, active: bool, room: usize) -> Option<(Vec<Run>, usize)> {
    let prefix = format!("{}:", index + 1);
    let flags = flags(tab);
    let fixed = prefix.len() + flags.len() + 2;
    if room <= fixed {
        return None;
    }
    let title = if tab.title.is_empty() {
        "?"
    } else {
        &tab.title
    };
    let title: String = title.chars().take(room - fixed).collect();
    let size = fixed + title.chars().count();
    let tone = if active { Tone::Accent } else { Tone::Label };
    let mut runs = vec![Run::new(prefix + &title, tone)];
    runs.extend(flags);
    runs.push(Run::new(
        format!(" {}", mode(tab)),
        if active { tone } else { Tone::Muted },
    ));
    Some((runs, size))
}

fn compact(tab: &Tab, width: usize) -> WidgetOutput {
    // When even the number and first letter won't fit, stack single cells.
    let mut runs = vec![Run::new(
        tab.title.chars().next().unwrap_or('?').to_string(),
        Tone::Accent,
    )];
    runs.extend(flags(tab));
    runs.push(Run::new(mode(tab), Tone::Accent));
    WidgetOutput::new(
        runs.chunks(width)
            .map(|row| fitted_line(row.to_vec(), width))
            .collect(),
    )
}

/// Project the strip into exactly `width` columns. The active label has
/// priority, followed by its neighbours to the right, then to the left.
/// At tiny widths the active initial, alerts and mode stack over several rows.
/// Empty models and zero columns need no rows.
#[must_use]
pub fn doc_strip(tabs: &DocTabs, width: usize) -> WidgetOutput {
    let Some(active) = tabs.active().filter(|_| width > 0) else {
        return WidgetOutput::new(vec![]);
    };
    let all = tabs.tabs();
    let i = all.iter().position(|t| t.id == active.id).unwrap_or(0);
    let Some((mut runs, cost)) = cell(active, i, true, width) else {
        return compact(active, width);
    };
    let mut left = width - cost;
    for range in [i + 1..all.len(), 0..i] {
        let backwards = range.end == i;
        for j in range {
            let j = if backwards { i - 1 - j } else { j };
            let Some((mut next, size)) = cell(&all[j], j, false, left.saturating_sub(2)) else {
                break;
            };
            left -= size + 2;
            if backwards {
                std::mem::swap(&mut runs, &mut next);
            }
            runs.push(Run::new("  ", Tone::Plain));
            runs.extend(next);
        }
    }
    WidgetOutput::new(vec![fitted_line(runs, width)])
}

/// Draw only the strip and return the unused area for a host-owned body.
/// If the terminal is shorter than the strip, the body is empty.
#[cfg(feature = "ratatui")]
pub fn render_doc_tabs(
    frame: &mut ratatui::Frame<'_>,
    area: ratatui::layout::Rect,
    tabs: &DocTabs,
    style: impl Fn(Tone) -> ratatui::style::Style,
) -> ratatui::layout::Rect {
    use ratatui::{layout::Rect, widgets::Paragraph};
    let lines = super::ratatui_lines(&doc_strip(tabs, area.width.into()), style);
    let height = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .min(area.height);
    frame.render_widget(Paragraph::new(lines), Rect { height, ..area });
    Rect {
        y: area.y.saturating_add(height),
        height: area.height - height,
        ..area
    }
}
