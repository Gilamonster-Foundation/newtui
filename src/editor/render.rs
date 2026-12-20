use super::{Editor, WrapMode};
use ratatui_core::{buffer::Buffer, layout::Rect, style::Style, widgets::Widget};

impl Editor {
    pub(super) fn apply_style(&mut self) {
        self.area.set_cursor_line_style(Style::default());
        self.area.set_cursor_style(self.cursor_style);
        self.area.set_placeholder_text(self.placeholder.clone());
        self.area.set_style(self.style);
        self.area.set_wrap_mode(self.wrap);
    }

    /// Style the editable cells and command line.
    pub fn set_style(&mut self, style: Style) {
        self.style = style;
        self.area.set_style(style);
    }

    /// Control the in-buffer caret. Use the body style to hide it while blurred.
    pub fn set_cursor_style(&mut self, style: Style) {
        self.cursor_style = style;
        self.area.set_cursor_style(style);
    }

    /// Show a hint when the draft is empty.
    pub fn set_placeholder(&mut self, hint: impl Into<String>) {
        self.placeholder = hint.into();
        self.area.set_placeholder_text(self.placeholder.clone());
    }

    /// Choose soft wrapping. Single-line fields always scroll horizontally.
    pub fn set_wrap_mode(&mut self, mode: WrapMode) {
        if self.multiline {
            self.wrap = mode;
            self.area.set_wrap_mode(mode);
        }
    }
}

impl Widget for &Editor {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let status = if self.confirming() {
            Some("Submit and exit? [y/N]".to_owned())
        } else {
            self.ex().map(|cmd| format!(":{cmd}"))
        };
        if let Some(status) = status {
            area.height -= 1;
            let width = usize::from(area.width);
            buf.set_stringn(area.x, area.bottom(), " ".repeat(width), width, self.style);
            buf.set_stringn(area.x, area.bottom(), status, width, self.style);
        }
        if !area.is_empty() {
            (&self.area).render(area, buf);
        }
    }
}

impl Editor {
    /// Place the caret at an absolute terminal cell in the last rendered
    /// child rectangle. The host decides which button or gesture calls this.
    /// Out-of-bounds hits and modal command prompts leave the draft alone.
    pub fn click(&mut self, area: Rect, x: u16, y: u16) -> bool {
        if !area.contains((x, y).into()) || self.ex().is_some() || self.confirming() {
            return false;
        }
        let (top, left) = self.area.scroll_offset();
        let row = usize::from(top) + usize::from(y - area.y);
        let col = usize::from(left) + usize::from(x - area.x);
        let hit = self.area.screen_to_data(row, col);
        self.place(hit.0, hit.1)
    }
}
