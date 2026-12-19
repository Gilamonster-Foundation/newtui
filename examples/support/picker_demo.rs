//! Recorder-only colors and navigation for the live Picker tour.
use super::{centered, picker_scenes::Scene};
use newtui::{ratatui_lines, Key, Tone};
use ratatui::{
    layout::{Constraint, Layout, Margin},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

struct Skin {
    name: &'static str,
    caption: &'static str,
    // Background, foreground, secondary text, focus and preview.
    colors: [u32; 5],
}

const SKINS: [Skin; 6] = [
    Skin {
        name: "Midnight",
        caption: "Editor preferences  /  two menus and a dial",
        colors: [0x101829, 0xe3ebff, 0x9aaed0, 0x94afff, 0x68e2cb],
    },
    Skin {
        name: "Paper",
        caption: "Airport search  /  type a city or airport code",
        colors: [0xfff5df, 0x392921, 0x79614c, 0x9b3714, 0x196454],
    },
    Skin {
        name: "Lagoon",
        caption: "Shared catalog  /  independent route filters",
        colors: [0x032d32, 0xd5fffa, 0x94c6c4, 0x52e2cc, 0xffda78],
    },
    Skin {
        name: "Orchid",
        caption: "Narrow layout  /  36 columns",
        colors: [0x2c1736, 0xf8eafa, 0xd8abd9, 0xff9ece, 0xb4d8ff],
    },
    Skin {
        name: "Ember",
        caption: "Room booking  /  Ctrl-R marks Studio as booked",
        colors: [0x251919, 0xfde9dd, 0xdab5a6, 0xffaa65, 0xffc7bb],
    },
    Skin {
        name: "Mono",
        caption: "Priority  /  search off, disabled stop",
        colors: [0x141414, 0xffffff, 0xcccccc, 0xffffff, 0xffffff],
    },
];

#[derive(Default)]
pub(super) struct PickerDemo {
    index: usize,
    scene: Scene,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new(0)
    }
}

impl PickerDemo {
    pub(super) fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Ctrl('c') => return true,
            Key::Char('q') if self.scene.finished() => return true,
            Key::Char(c @ '1'..='6') => {
                self.index = c as usize - '1' as usize;
                self.reset();
            }
            Key::Char('r') if self.scene.finished() => self.reset(),
            _ => self.scene.handle(key),
        }
        false
    }

    pub(super) fn reset(&mut self) {
        self.scene = Scene::new(self.index);
    }

    pub(super) fn render(&self, frame: &mut Frame<'_>) {
        let skin = &SKINS[self.index];
        let [background, text, muted, accent, preview] = skin.colors.map(Color::from_u32);
        let base = Style::default().bg(background).fg(text);
        let strong = base.fg(accent).add_modifier(Modifier::BOLD);
        frame.render_widget(Block::default().style(base), frame.area());
        let area = centered(frame.area(), 82, 18);
        let [heading, panel, status, controls] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .areas(area);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    format!(" PICKER   {:02} / 06   ", self.index + 1),
                    base.fg(muted),
                ),
                Span::styled(skin.name, strong),
            ])),
            heading,
        );
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(base.fg(muted))
            .title(Span::styled(format!(" {} ", skin.caption), base));
        let body = block.inner(panel).inner(Margin {
            horizontal: 2,
            vertical: 0,
        });
        frame.render_widget(block, panel);
        let width = if self.index == 3 {
            36.min(body.width)
        } else {
            body.width
        };
        let output = self
            .scene
            .output(usize::from(width), usize::from(body.height));
        let lines = ratatui_lines(&output, |tone| match tone {
            Tone::Accent => strong,
            Tone::Label => base.fg(preview),
            Tone::Muted => base.fg(muted),
            Tone::Caution => base.fg(preview).add_modifier(Modifier::BOLD),
            _ => base,
        });
        frame.render_widget(Paragraph::new(lines), centered(body, width, body.height));
        frame.render_widget(
            Paragraph::new(format!("\n {}", self.scene.status()))
                .style(base.fg(preview).add_modifier(Modifier::BOLD)),
            status,
        );
        frame.render_widget(
            Paragraph::new(" 1–6 switch example     F4 reset     Ctrl-C quit")
                .style(base.fg(muted)),
            controls,
        );
    }
}
