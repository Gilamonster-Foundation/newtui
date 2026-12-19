//! Terminal host for the settings and simulated review scenes.
#[path = "approval.rs"]
mod approval;

use super::{
    centered,
    fixtures::{DialerPreview, Scenario},
};
use approval::Review;
use newtui::{ratatui_lines, Key, Tone};
use ratatui::{
    layout::{Constraint, Layout, Margin},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

pub(super) enum DialerDemo {
    Settings {
        form: Box<DialerPreview>,
        compact: bool,
    },
    Approval(Box<Review>),
}

impl Default for DialerDemo {
    fn default() -> Self {
        Self::Settings {
            form: Box::new(DialerPreview::new(Scenario::Normal)),
            compact: false,
        }
    }
}

impl DialerDemo {
    pub(super) fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Ctrl('c') | Key::Char('q') => return true,
            Key::Char('s') => *self = Self::default(),
            Key::Char('a') => *self = Self::Approval(Box::default()),
            Key::Char('r') => {
                *self = match self {
                    Self::Settings { .. } => Self::default(),
                    Self::Approval(_) => Self::Approval(Box::default()),
                }
            }
            _ => match self {
                Self::Settings { form, compact } => {
                    if key == Key::Char('c') {
                        *compact = !*compact;
                    } else {
                        form.handle(key);
                    }
                }
                Self::Approval(review) => {
                    review.handle(key);
                }
            },
        }
        false
    }

    pub(super) fn render(&mut self, frame: &mut Frame<'_>) {
        let (title, accent, help) = match self {
            Self::Settings { .. } => (
                "Interface preferences",
                0x65ebcb,
                "↑↓ row    ←→ adjust    c compact    Enter apply    Esc cancel",
            ),
            Self::Approval(_) => (
                "Review command  /  simulation",
                0xffbf74,
                "No command runs. No permissions change.",
            ),
        };
        let base = Style::default()
            .bg(Color::from_u32(0x0e1829))
            .fg(Color::from_u32(0xe1edff));
        let quiet = base.fg(Color::from_u32(0x9aafcc));
        let strong = base
            .fg(Color::from_u32(accent))
            .add_modifier(Modifier::BOLD);
        frame.render_widget(Block::default().style(base), frame.area());
        let [heading, panel, status, controls] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .areas(centered(frame.area(), 70, 16));
        let header = Line::from(vec![
            Span::styled(" DIALER   /   ", quiet),
            Span::styled(title, strong),
        ]);
        frame.render_widget(Paragraph::new(header), heading);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(quiet);
        let inner = block.inner(panel).inner(Margin {
            horizontal: 3,
            vertical: 0,
        });
        frame.render_widget(block, panel);
        let [body, hint] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(inner);
        let (width, height) = (usize::from(body.width), usize::from(body.height));
        let (output, caption) = match self {
            Self::Settings { form, compact } => {
                let columns = if *compact { width.min(20) } else { width };
                (form.output(columns, height), form.status())
            }
            Self::Approval(review) => (review.output(width, height), review.status()),
        };
        let lines = ratatui_lines(&output, |tone| match tone {
            Tone::Accent => strong,
            Tone::Muted => quiet,
            _ => base,
        });
        let area = centered(body, body.width, lines.len() as u16);
        frame.render_widget(Paragraph::new(lines), area);
        frame.render_widget(Paragraph::new(help).style(quiet), hint);
        frame.render_widget(Paragraph::new(format!(" {caption}")).style(strong), status);
        frame.render_widget(
            Paragraph::new(" s settings     a approval     r restart     q quit").style(quiet),
            controls,
        );
    }
}
