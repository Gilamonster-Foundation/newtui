//! A thin terminal host for the two catalog definitions.
use super::{
    centered,
    fixtures::{CompoundPreview, Scenario},
};
use newtui::{ratatui_lines, Key, Tone};
use ratatui::{
    layout::{Constraint, Layout, Margin},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

pub(super) struct CompoundDemo {
    example: CompoundPreview,
    narrow: bool,
}

impl Default for CompoundDemo {
    fn default() -> Self {
        Self {
            example: CompoundPreview::new(Scenario::Normal),
            narrow: false,
        }
    }
}

impl CompoundDemo {
    pub(super) fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Ctrl('c') => return true,
            Key::Char('q') if self.example.finished() => return true,
            Key::Ctrl('n') => self.narrow = !self.narrow,
            _ => self.example.handle(key),
        }
        false
    }

    pub(super) fn render(&self, frame: &mut Frame<'_>) {
        let base = Style::default()
            .bg(Color::from_u32(0x101824))
            .fg(Color::from_u32(0xe5eeff));
        let muted = base.fg(Color::from_u32(0x9eafca));
        let title = base
            .fg(Color::from_u32(0x73e2c1))
            .add_modifier(Modifier::BOLD);
        let focus = base
            .fg(Color::from_u32(0xffcc87))
            .add_modifier(Modifier::BOLD);
        frame.render_widget(Block::default().style(base), frame.area());
        let [heading, panel, preview, controls] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .areas(centered(frame.area(), 86, 17));
        let head = Line::from(vec![
            Span::styled(" COMPOUND PICKER   /   ", muted),
            Span::styled(self.example.title(), title),
            Span::styled(if self.narrow { "    36 columns" } else { "" }, muted),
        ]);
        frame.render_widget(Paragraph::new(head), heading);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(muted);
        let body = block.inner(panel).inner(Margin {
            horizontal: 2,
            vertical: 0,
        });
        frame.render_widget(block, panel);
        let cols = if self.narrow {
            body.width.min(36)
        } else {
            body.width
        };
        let output = self
            .example
            .output(usize::from(cols), usize::from(body.height));
        let lines = ratatui_lines(&output, |tone| match tone {
            Tone::Accent => focus,
            Tone::Caution => base.fg(Color::from_u32(0xff9292)),
            Tone::Label => base,
            Tone::Muted => muted,
            _ => base,
        });
        frame.render_widget(Paragraph::new(lines), centered(body, cols, body.height));
        frame.render_widget(
            Paragraph::new(format!(" {}", self.example.status())).style(title),
            preview,
        );
        frame.render_widget(
            Paragraph::new(
                " Ctrl-G switch example     Ctrl-N width     Ctrl-R restart     Ctrl-C quit",
            )
            .style(muted),
            controls,
        );
    }
}
