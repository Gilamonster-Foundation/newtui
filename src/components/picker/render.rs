//! One bounded menu under stable field columns. All surfaces share these cells.

use super::Picker;
use crate::{declared_glyph_or_replacement, Run, Tone, WidgetLine, WidgetOutput};

/// A picker or a host-owned sibling in a single focus row.
#[derive(Clone, Copy, Debug)]
pub enum PickerField<'a> {
    /// The menu is drawn only for the focused, expanded picker.
    Picker(&'a Picker),
    /// Another control, for example a short dial.
    Summary {
        /// Display text without a focus marker.
        text: &'a str,
        /// Columns reserved for the widest value, excluding the marker.
        width: usize,
    },
}

impl PickerField<'_> {
    fn width(self) -> usize {
        let content = match self {
            Self::Picker(p) => {
                let longest = p
                    .catalog
                    .choices()
                    .iter()
                    .map(|c| c.label.chars().count())
                    .max()
                    .unwrap_or(1);
                p.spec.label.chars().count() + 3 + longest
            }
            Self::Summary { width, .. } => width,
        };
        content.saturating_add(2)
    }

    fn tone(self, focused: bool) -> Tone {
        match (focused, self) {
            (true, _) => Tone::Accent,
            (false, Self::Summary { .. }) => Tone::Muted,
            (false, Self::Picker(_)) => Tone::Label,
        }
    }

    fn text(self, focused: bool, width: usize) -> String {
        let marker = if focused { "› " } else { "  " };
        let body = match self {
            Self::Picker(p) => {
                let label = &p.spec.label;
                let value = p.summary();
                let arrow = if focused && p.expanded { "▴" } else { "▾" };
                if label.chars().count() + 6 > width {
                    format!("{} {value}", clip(label, width.saturating_sub(4) / 2))
                } else {
                    format!("{label} {value} {arrow}")
                }
            }
            Self::Summary { text, .. } => text.to_owned(),
        };
        fit(&format!("{marker}{body}"), width)
    }
}

fn clip(text: &str, width: usize) -> String {
    let mut chars = text.chars().map(declared_glyph_or_replacement);
    let mut out: String = chars.by_ref().take(width).collect();
    if chars.next().is_some() && width > 1 {
        out.pop();
        out.push('…');
    }
    out
}

fn fit(text: &str, width: usize) -> String {
    let text = clip(text, width);
    format!("{text:<width$}")
}

fn line(text: &str, tone: Tone, width: usize) -> WidgetLine {
    WidgetLine::new(vec![Run::new(fit(text, width), tone)])
}

impl Picker {
    /// Render standalone cells. Use `newtui::ratatui_lines` with the optional
    /// ratatui feature to supply a palette.
    #[must_use]
    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        let short = match (self.expanded, self.valid()) {
            (true, true) => "↑↓ ←→ Enter Esc",
            (true, false) => "↑↓ Esc collapse",
            (false, true) => "↑↓ Enter Esc",
            (false, false) => "↑↓ Esc cancel",
        };
        let help = if self.result.is_some() || self.help().chars().count() <= width {
            self.help()
        } else {
            short
        };
        picker_row(&[PickerField::Picker(self)], 0, width, height, help)
    }

    /// The same rectangle without styling, with newlines between rows.
    #[must_use]
    pub fn plain_text(&self, width: usize, height: usize) -> String {
        self.output(width, height)
            .lines
            .iter()
            .map(WidgetLine::text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn draw_menu(&self, lines: &mut Vec<WidgetLine>, x: usize, width: usize, end: usize) {
        let indent = " ".repeat(x);
        let mut remaining = end.saturating_sub(lines.len());
        let mut push = |text: &str, tone| lines.push(line(&format!("{indent}{text}"), tone, width));
        if remaining == 0 {
            return;
        }
        if let Some(message) = self.message() {
            push(&message, Tone::Caution);
            remaining -= 1;
        }
        if remaining > 1 || (remaining == 1 && self.matches.is_empty()) {
            let current = format!("* {}", self.current_label());
            if self.spec.search.is_some() {
                let available = (width - x).saturating_sub(4);
                let query = clip(&self.query, available / 2);
                push(&format!("/ {query}  {current}"), Tone::Label);
            } else {
                push(&current, Tone::Label);
            }
            remaining -= 1;
        }
        let rows = self.menu();
        let cursor = rows.iter().position(|r| r.selected).unwrap_or(0);
        let start = (cursor + 1).saturating_sub(remaining);
        let above = self.top > 0 || start > 0;
        let below = self.matches.len() - self.top > self.limit() || rows.len() > start + remaining;
        for (index, row) in rows.iter().skip(start).take(remaining).enumerate() {
            let (text, tone) = if row.label.is_empty() {
                (format!("   {}", row.value), Tone::Muted)
            } else {
                let marker = if row.selected { "›" } else { " " };
                let offset = if row.selected { self.offset } else { 0 };
                let value: String = row.value.chars().skip(offset).collect();
                (
                    format!("{marker}{} {value}{}", row.label, row.note),
                    if row.selected {
                        Tone::Accent
                    } else {
                        Tone::Plain
                    },
                )
            };
            let first = index == 0 && above;
            let last = (index + 1 == remaining || start + index + 1 == rows.len()) && below;
            let cue = match (first, last) {
                (true, true) => "↕",
                (true, false) => "↑",
                (false, true) => "↓",
                _ => "",
            };
            if cue.is_empty() {
                push(&text, tone);
            } else {
                push(
                    &format!("{} {cue}", fit(&text, (width - x).saturating_sub(2))),
                    tone,
                );
            }
        }
    }
}

/// Place stable summaries above the focused field's menu, stacking them when
/// they no longer fit. The host supplies the actual traversal and apply hint.
/// With too few rows, keep the focused summary first, then help and the cursor.
#[must_use]
pub fn picker_row(
    fields: &[PickerField<'_>],
    focus: usize,
    width: usize,
    height: usize,
    footer: &str,
) -> WidgetOutput {
    let mut lines = Vec::new();
    let mut anchor = 0;
    let end = height.saturating_sub(usize::from(height > 1));
    let total = fields
        .iter()
        .fold(0usize, |n, f| n.saturating_add(f.width()).saturating_add(2))
        .saturating_sub(2);
    if end > 0 && total <= width {
        let mut runs = Vec::new();
        let mut x = 0;
        for (i, field) in fields.iter().enumerate() {
            if i == focus {
                anchor = x;
            }
            let columns = field.width() + if i + 1 < fields.len() { 2 } else { 0 };
            runs.push(Run::new(
                field.text(i == focus, columns),
                field.tone(i == focus),
            ));
            x += columns;
        }
        runs.push(Run::new(" ".repeat(width - x), Tone::Plain));
        lines.push(WidgetLine::new(runs));
    } else if end > 0 {
        let only_focus = fields.len() >= end;
        for (i, field) in fields.iter().enumerate() {
            if only_focus && i != focus {
                continue;
            }
            let tone = field.tone(i == focus);
            lines.push(line(&field.text(i == focus, width), tone, width));
        }
    }
    if let Some(PickerField::Picker(p)) = fields.get(focus) {
        if p.expanded {
            p.draw_menu(&mut lines, anchor, width, end);
        } else if lines.len() < end {
            if let Some(reason) = p.message() {
                lines.push(line(&reason, Tone::Caution, width));
            }
        }
    }
    lines.resize_with(end, || WidgetLine::plain(" ".repeat(width)));
    if height > 1 {
        lines.push(line(footer, Tone::Muted, width));
    }
    WidgetOutput::new(lines)
}
