use newtui::{
    interface::{
        dialog::Command,
        scrollbar::{Scrollbars, Symbols},
    },
    Key, Keymap,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;
use unicode_width::UnicodeWidthChar;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum Action {
    Place,
    Mode,
    Wrap,
    Open,
    Focus,
    Style,
    Center,
    Receipt,
    Quit,
    Key(Key),
}

// Match the spill viewport. These are host choices, not NewtUI defaults.
const SPILL: Scrollbars = theme(Some(('▲', '▼')), Some(('◀', '▶')), '▒', '▒', '▓');
const PLAIN: Scrollbars = theme(None, None, '│', '─', '●');

const fn theme(
    vertical: Option<(char, char)>,
    horizontal: Option<(char, char)>,
    column: char,
    row: char,
    thumb: char,
) -> Scrollbars {
    Scrollbars {
        vertical: Some(Symbols {
            arrows: vertical,
            track: column,
            thumb,
        }),
        horizontal: Some(Symbols {
            arrows: horizontal,
            track: row,
            thumb,
        }),
    }
}

fn parse_symbols(s: &str) -> Option<Scrollbars> {
    let cells = s.chars().collect::<Vec<_>>();
    if cells.iter().any(|c| c.width() != Some(1)) {
        return None;
    }
    let (vertical, horizontal, track, thumb) = match *cells.as_slice() {
        [up, down, left, right, track, thumb] => {
            (Some((up, down)), Some((left, right)), track, thumb)
        }
        [up, down, track, thumb] => (Some((up, down)), Some(('◀', '▶')), track, thumb),
        [track, thumb] => (None, None, track, thumb),
        _ => return None,
    };
    (track != thumb).then_some(theme(vertical, horizontal, track, track, thumb))
}

pub(super) struct Controls {
    pub bars: Scrollbars,
    alternate: Scrollbars,
    pub map: Keymap<Key, Command>,
}

impl Controls {
    pub fn parse(mut args: impl Iterator<Item = String>) -> io::Result<Option<Self>> {
        let mut map = Command::bindings();
        let mut bars = SPILL;
        let usage = "dialog [--bind accept=y] [--bind close=q] [--scrollbar '^v|#']\n\
            Scrollbar glyphs in order: [up down [left right]] track thumb. Try '^v<>|#' or '.@'.\n\
            Actions: next previous accept close block up down pan-left pan-right release\n\
            Keys: one printable character, Ctrl+letter, Tab, Enter, Esc, or an arrow\n\
            F2 placement   F3 modality   F4 wrap   F5 reopen   F6 focus   F7 scrollbar   F8 center   Ctrl+C quit";
        let err = || io::Error::new(io::ErrorKind::InvalidInput, usage);
        while let Some(arg) = args.next() {
            if arg == "--help" {
                println!("{usage}");
                return Ok(None);
            }
            if arg == "--scrollbar" {
                bars = args
                    .next()
                    .as_deref()
                    .and_then(parse_symbols)
                    .ok_or_else(err)?;
                continue;
            }
            if arg != "--bind" {
                return Err(err());
            }
            let binding = args.next().ok_or_else(err)?;
            let (action, key) = binding.split_once('=').ok_or_else(err)?;
            let command = match action {
                "next" => Command::Next,
                "previous" => Command::Previous,
                "accept" => Command::Accept,
                "close" => Command::Close,
                "block" => Command::NextBlock,
                "release" => Command::Release,
                "up" => Command::Up,
                "down" => Command::Down,
                "pan-left" => Command::PanLeft,
                "pan-right" => Command::PanRight,
                _ => return Err(err()),
            };
            let scalar = |text: &str| {
                if text.chars().count() == 1 {
                    text.chars().next().filter(|c| !c.is_control())
                } else {
                    None
                }
            };
            let lower = key.to_ascii_lowercase();
            let key = match lower.as_str() {
                "esc" => Key::Esc,
                "enter" => Key::Enter,
                "tab" => Key::Tab,
                "up" => Key::Up,
                "down" => Key::Down,
                "left" => Key::Left,
                "right" => Key::Right,
                "ctrl+c" => return Err(err()),
                _ if lower.starts_with("ctrl+") => Key::Ctrl(
                    scalar(&lower[5..])
                        .filter(char::is_ascii_alphabetic)
                        .ok_or_else(err)?,
                ),
                _ => Key::Char(scalar(key).ok_or_else(err)?),
            };
            map.replace(command, [key]);
        }
        if [Command::Close, Command::Accept]
            .iter()
            .any(|cmd| map.keys_for(cmd).next().is_none())
        {
            return Err(err());
        }
        let alternate = if bars == SPILL { PLAIN } else { SPILL };
        Ok(Some(Self {
            map,
            bars,
            alternate,
        }))
    }

    pub fn swap_style(&mut self) {
        std::mem::swap(&mut self.bars, &mut self.alternate);
    }

    pub fn hint(&self, c: Command) -> String {
        self.map
            .keys_for(&c)
            .next()
            .map_or_else(|| "–".into(), ToString::to_string)
    }
}

pub(super) fn action(k: KeyEvent) -> Action {
    let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
    Action::Key(match k.code {
        KeyCode::F(2) => return Action::Place,
        KeyCode::F(3) => return Action::Mode,
        KeyCode::F(4) => return Action::Wrap,
        KeyCode::F(5) => return Action::Open,
        KeyCode::F(6) => return Action::Focus,
        KeyCode::F(7) => return Action::Style,
        KeyCode::F(8) => return Action::Center,
        KeyCode::Char('c') if ctrl => return Action::Quit,
        KeyCode::Char(c) if ctrl => Key::Ctrl(c),
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Esc => Key::Esc,
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        _ => Key::Other,
    })
}
