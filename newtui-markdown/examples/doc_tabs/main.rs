//! Operator-driven runbook simulation. All files and writes are in memory.
mod host;

use host::Demo;
use newtui::{components::doc_tabs::Mode, render_doc_tabs, Component, Key, Tone};
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint::*, Layout, Margin},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
    Frame,
};

const SKY: Color = Color::Rgb(126, 211, 252);
const GOLD: Color = Color::Rgb(255, 203, 119);
const ROSE: Color = Color::Rgb(255, 142, 160);
const SUB: Color = Color::Rgb(151, 168, 203);
const INK: Color = Color::Rgb(22, 27, 46);

fn strip(tone: Tone) -> Style {
    match tone {
        Tone::Accent => Style::default().bg(SKY).fg(INK).bold(),
        Tone::Critical => Style::default().bg(ROSE).fg(INK).bold(),
        Tone::Caution => Style::default().bg(GOLD).fg(INK).bold(),
        _ => Style::default().fg(SUB),
    }
}

fn draw(frame: &mut Frame<'_>, demo: &mut Demo) {
    let area = frame.area();
    frame.render_widget(Block::default().bg(INK), area);
    let area = area.inner(Margin::new(1, 0));
    let [header, body, status, keys] =
        Layout::vertical([Length(2), Min(0), Length(1), Length(1)]).areas(area);
    let tabs = demo.docs.tabs();
    let current = tabs.active();
    let (mode, color) = match current.map(|t| t.mode) {
        Some(Mode::Edit) => (" EDIT ", GOLD),
        Some(Mode::View) => (" VIEW ", SKY),
        None => (" OPEN ", SUB),
    };
    frame.render_widget(
        Line::from(vec![
            " NEWTUI ".bg(SKY).fg(INK).bold(),
            "   DOCUMENT TABS   ".bold(),
            " /   Runbooks     ".fg(SUB),
            "In-memory demo".fg(SUB),
        ]),
        header,
    );
    let body = render_doc_tabs(frame, body, tabs, strip);
    let mut heading = vec![" ".into(), mode.fg(INK).bg(color).bold(), " ".into()];
    if let Some(tab) = current {
        heading.push(Span::styled(
            format!(" {}  ", tab.title),
            Style::default().fg(color),
        ));
        if tab.dirty {
            heading.push(" * unsaved  ".fg(GOLD));
        }
        if tab.stale {
            heading.push(" ! external changes  ".fg(ROSE));
        }
    }
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Color::Rgb(72, 94, 136))
        .title(Line::from(heading));
    let inner = block.inner(body).inner(Margin::new(2, 1));
    frame.render_widget(block, body);
    let (msg, accent) = if tabs.confirming() {
        (tabs.view().footer, ROSE)
    } else if demo.confirm_write {
        (
            "Overwrite the external revision? Enter overwrites, any other key keeps".into(),
            ROSE,
        )
    } else if let Some(command) = &demo.command {
        (format!("{command}▎"), SKY)
    } else if !demo.status.is_empty() {
        (demo.status.clone(), GOLD)
    } else if current.is_some_and(|t| t.stale) {
        (
            "A newer version exists. Save asks before overwriting.".into(),
            ROSE,
        )
    } else {
        (
            "* unsaved    ! changed externally    /view notes.md in View".into(),
            SUB,
        )
    };
    frame.render_widget(Paragraph::new(msg).fg(accent).bold(), status);
    frame.render_widget(
        Line::from(vec![
            "Tab".fg(SKY),
            " switch   ".fg(SUB),
            "^E".fg(SKY),
            " view/edit   ".fg(SUB),
            "^S".fg(SKY),
            " save   ".fg(SUB),
            "^R".fg(SKY),
            " simulate update   ".fg(SUB),
            "^W".fg(SKY),
            " close   ".fg(SUB),
            "Esc".fg(SKY),
            " exit".fg(SUB),
        ]),
        keys,
    );
    if current.is_none() {
        frame.render_widget("Open a document with /view rollout.md", inner);
    }
    demo.docs.draw_body(frame, inner);
}

fn decode(event: KeyEvent) -> Key {
    match event.code {
        KeyCode::Char(c) if event.modifiers.contains(KeyModifiers::CONTROL) => Key::Ctrl(c),
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Esc => Key::Esc,
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Ctrl('d'),
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Down => Key::Down,
        KeyCode::Up => Key::Up,
        _ => Key::Other,
    }
}

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut demo = Demo::default();
        loop {
            terminal.draw(|frame| draw(frame, &mut demo))?;
            if let Event::Key(event) = event::read()? {
                if event.kind == KeyEventKind::Press && demo.handle(decode(event)) {
                    return Ok(());
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};
    #[test]
    fn render_real_runbook_and_prompt() {
        let mut t = Terminal::new(TestBackend::new(87, 24)).unwrap();
        let mut demo = Demo::default();
        for (keys, expected) in [
            (vec![], "Edge rollout"),
            (
                vec![Key::Ctrl('e'), Key::Char('a'), Key::Ctrl('w')],
                "Discard unsaved changes?",
            ),
        ] {
            for k in keys {
                demo.handle(k);
            }
            t.draw(|frame| draw(frame, &mut demo)).unwrap();
            let text: String = t
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(text.contains(expected), "{text}");
        }
    }
}
