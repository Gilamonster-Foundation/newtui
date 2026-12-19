//! Standalone interactive CI and rollout examples.
use super::{
    centered,
    fixtures::{AccordionPreview, Scenario},
};
use newtui::{ratatui_lines, Key, Tone};
use ratatui::{
    layout::{Constraint::*, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
    Frame,
};

pub(super) struct AccordionDemo {
    preview: AccordionPreview,
    content: Rect,
    narrow: bool,
}

impl Default for AccordionDemo {
    fn default() -> Self {
        Self {
            preview: AccordionPreview::new(Scenario::Normal),
            content: Rect::default(),
            narrow: false,
        }
    }
}

impl AccordionDemo {
    pub(super) fn advance(&mut self, ticks: usize) -> bool {
        self.preview.advance(ticks)
    }

    pub(super) fn click(&mut self, column: u16, row: u16) {
        if self.content.contains((column, row).into()) {
            self.preview.click(usize::from(row - self.content.y));
        }
    }

    pub(super) fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Char('q') | Key::Ctrl('c') => return true,
            Key::Char('n') => self.narrow = !self.narrow,
            _ => return self.preview.handle(key),
        }
        false
    }

    pub(super) fn render(&mut self, frame: &mut Frame<'_>) {
        let ink = Color::from_u32(0x111a29);
        let mint = Color::from_u32(0x63ebc0);
        let gold = Color::from_u32(0xffce81);
        let blue = Color::from_u32(0x84cbff);
        let muted = Color::from_u32(0x93a8bf);
        let plain = Style::default().fg(Color::from_u32(0xdae5f2)).bg(ink);
        frame.render_widget(Block::default().style(plain), frame.area());
        let [header, body, caption, keys] =
            Layout::vertical([Length(2), Min(0), Length(2), Length(2)]).areas(centered(
                frame.area(),
                86,
                22,
            ));
        let top = Line::from(vec![
            " ACCORDION ".bg(mint).fg(ink).bold(),
            "   /   ".fg(muted),
            self.preview.name().bold(),
            "     ".into(),
            self.preview.phase().fg(gold).bold(),
            if self.narrow {
                "    34 columns".fg(muted)
            } else {
                "".into()
            },
        ]);
        frame.render_widget(top, header);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Color::from_u32(0x405b78))
            .title("  ACTIVITY  ".fg(muted))
            .title_bottom("  + rows folded  ".fg(muted));
        let inner = block.inner(body).inner(Margin::new(2, 1));
        let width = if self.narrow {
            inner.width.min(34)
        } else {
            inner.width
        };
        self.content = centered(inner, width, inner.height);
        self.preview.resize(inner.height.into());
        let lines = ratatui_lines(&self.preview.output(width.into()), |tone| match tone {
            Tone::Label => plain.bold(),
            Tone::Accent => plain.fg(blue).bold(),
            Tone::Healthy => plain.fg(mint),
            Tone::Critical => plain.fg(Color::from_u32(0xff8997)),
            Tone::Caution => plain.fg(gold).bold(),
            Tone::Muted => plain.fg(muted),
            _ => plain,
        });
        frame.render_widget(block, body);
        frame.render_widget(Paragraph::new(lines), self.content);
        frame.render_widget(
            Line::from(vec!["  ●  ".fg(blue), self.preview.status().fg(blue)]),
            caption,
        );
        let rows = vec![
            Line::from(vec![
                " Tab".fg(mint),
                " header   ".fg(muted),
                "↑↓".fg(mint),
                " scroll   ".fg(muted),
                "Enter".fg(mint),
                " fold   ".fg(muted),
                "End".fg(mint),
                " follow   ".fg(muted),
                "i".fg(mint),
                " enter child   ".fg(muted),
                "Esc".fg(mint),
                " back".fg(muted),
            ]),
            Line::from(vec![
                " d".fg(mint),
                " CI / deployment   ".fg(muted),
                "p".fg(mint),
                " pause   ".fg(muted),
                ".".fg(mint),
                " step   ".fg(muted),
                "r".fg(mint),
                " replay   ".fg(muted),
                "n".fg(mint),
                " narrow   ".fg(muted),
                "q".fg(mint),
                " quit".fg(muted),
            ]),
        ];
        frame.render_widget(Paragraph::new(rows), keys);
    }
}
