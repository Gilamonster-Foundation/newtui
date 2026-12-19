//! One row of single-column cells, shared by plain text and ratatui.
use super::Dialer;
use crate::{declared_glyph_or_replacement, Run, Tone, WidgetLine, WidgetOutput};

impl Dialer {
    /// Space for a focus marker, caption, arrows, segments and widest value.
    #[must_use]
    pub fn preferred_width(&self) -> usize {
        self.spec.label.chars().count() + 10 + self.stops().len() + self.value_width()
    }

    fn value_width(&self) -> usize {
        self.stops()
            .iter()
            .map(|c| c.label.chars().count())
            .max()
            .unwrap_or(0)
    }

    /// The dial without a cursor or padding, for hosts drawing their own focus marker.
    #[must_use]
    pub fn summary(&self, width: usize) -> String {
        self.body(width, 0)
    }

    fn body(&self, width: usize, label_columns: usize) -> String {
        let ascii = self.spec.ascii;
        let (left, full, empty, right) = if ascii {
            ('<', '#', '.', '>')
        } else {
            ('←', '■', '□', '→')
        };
        let label = &self.spec.label;
        let columns = label_columns.max(label.chars().count());
        let text = if let Some(stop) = self.candidate() {
            let value = &stop.label;
            let n = self.stops().len();
            let at = self.position().unwrap_or_default();
            let labeled = columns.saturating_add(self.value_width());
            if width >= labeled.saturating_add(8 + n) {
                let l = if self.can_left() { left } else { ' ' };
                let r = if self.can_right() { right } else { ' ' };
                let bar: String = (0..n).map(|i| if i < at { full } else { empty }).collect();
                format!("{label:<columns$}  {l} {bar} {r}  {value}")
            } else {
                let digits = n.to_string().len();
                let short = format!("{at:>digits$}/{n} {value}");
                if labeled.saturating_add(3 + digits * 2) <= width {
                    format!("{label:<columns$} {short}")
                } else {
                    short
                }
            }
        } else {
            let reason = self.message().unwrap_or_default();
            if label.chars().count() + reason.chars().count() + 2 <= width {
                format!("{label}  {reason}")
            } else {
                reason.to_owned()
            }
        };
        let mut cells: String = text
            .chars()
            .take(width)
            .map(|c| {
                if ascii && !c.is_ascii() {
                    '?'
                } else {
                    declared_glyph_or_replacement(c)
                }
            })
            .collect();
        if width > 1 && text.chars().count() > width {
            cells.pop();
            cells.push(if ascii { '~' } else { '…' });
        }
        cells
    }

    /// A single dial row. Supply the widest caption length in a vertical
    /// group to align its meters. Compact rows prioritize position and value.
    #[must_use]
    pub fn line(&self, width: usize, label_columns: usize) -> WidgetLine {
        let marker = match (self.focused, self.spec.ascii) {
            (false, _) => ' ',
            (true, true) => '>',
            (true, false) => '›',
        };
        let cells = match width {
            0 => String::new(),
            1 => marker.to_string(),
            _ => format!("{marker} {}", self.body(width - 2, label_columns)),
        };
        let tone = if !self.focused {
            Tone::Muted
        } else if self.valid() {
            Tone::Accent
        } else {
            Tone::Caution
        };
        WidgetLine::new(vec![Run::new(format!("{cells:<width$}"), tone)])
    }

    /// One bounded row. Pass to `newtui::ratatui_lines` with a host palette.
    #[must_use]
    pub fn output(&self, width: usize) -> WidgetOutput {
        WidgetOutput::new(vec![self.line(width, 0)])
    }

    /// The same single row without styling, padded to the requested width.
    #[must_use]
    pub fn plain_text(&self, width: usize) -> String {
        self.line(width, 0).text()
    }
}
