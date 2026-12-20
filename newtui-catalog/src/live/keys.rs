//! Physical shortcuts belong to the application. The scripted tour uses
//! logical inputs directly so its result is independent of this table.
use newtui::{Key, Keymap};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shortcut {
    Catalog,
    Fields,
    Mode,
    Quit,
    Switch,
    Theme,
    Replay,
    Pause,
    Banner,
    Spill,
    Preview,
    Ascii,
    Help,
    Width,
    Browse(Key),
    Edit(Key),
}

use Shortcut::*;

const DEFAULTS: &[(&str, Shortcut, &str)] = &[
    ("catalog", Catalog, "F1"),
    ("fields", Fields, "Alt+e"),
    ("mode", Mode, "Alt+m"),
    ("quit", Quit, "Ctrl+c"),
    ("switch", Switch, "F2"),
    ("theme", Theme, "F3"),
    ("replay", Replay, "F4"),
    ("pause", Pause, "F5"),
    ("banner", Banner, "F6"),
    ("spill", Spill, "F7"),
    ("preview", Preview, "F8"),
    ("ascii", Ascii, "F9"),
    ("help", Help, "F10"),
    ("width", Width, "F11"),
    ("next", Browse(Key::Tab), "Tab"),
    ("previous", Browse(Key::BackTab), "Shift+Tab"),
    ("up", Browse(Key::Up), "Up"),
    ("down", Browse(Key::Down), "Down"),
    ("page-up", Browse(Key::PageUp), "PageUp"),
    ("page-down", Browse(Key::PageDown), "PageDown"),
    ("first", Browse(Key::Home), "Home"),
    ("follow", Browse(Key::End), "End"),
    ("toggle", Browse(Key::Enter), "Enter,Space"),
    ("open", Browse(Key::Right), "Right"),
    ("close", Browse(Key::Left), "Left"),
    ("inspect", Browse(Key::Char('i')), "i"),
    ("dismiss", Browse(Key::Char('d')), "d"),
    ("back", Browse(Key::Esc), "Esc"),
    ("history", Edit(Key::Tab), "Tab,Up,PageUp"),
    ("plan", Edit(Key::BackTab), "Shift+Tab"),
    ("submit", Edit(Key::Enter), "Enter"),
    ("escape", Edit(Key::Esc), "Esc"),
    ("newline", Edit(Key::Ctrl('j')), "Ctrl+j"),
    ("clear", Edit(Key::Ctrl('u')), "Ctrl+u"),
    ("left", Edit(Key::Left), "Left"),
    ("right", Edit(Key::Right), "Right"),
    ("start", Edit(Key::Home), "Home,Ctrl+a"),
    ("end", Edit(Key::End), "End,Ctrl+e"),
    ("backspace", Edit(Key::Backspace), "Backspace"),
    ("delete", Edit(Key::Ctrl('d')), "Delete,Ctrl+d"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scope {
    Global,
    Browser,
    Input,
}

impl Shortcut {
    fn scope(self) -> Scope {
        match self {
            Browse(_) => Scope::Browser,
            Edit(_) => Scope::Input,
            _ => Scope::Global,
        }
    }

    fn name(self) -> &'static str {
        DEFAULTS
            .iter()
            .find(|(_, action, _)| *action == self)
            .unwrap()
            .0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Chord(KeyCode, KeyModifiers);

impl Chord {
    fn new(mut code: KeyCode, mut mods: KeyModifiers) -> Self {
        if code == KeyCode::BackTab {
            code = KeyCode::Tab;
            mods.insert(KeyModifiers::SHIFT);
        }
        if let KeyCode::Char(ch) = code {
            if mods.contains(KeyModifiers::CONTROL) {
                code = KeyCode::Char(ch.to_ascii_lowercase());
            } else if mods.contains(KeyModifiers::SHIFT) {
                code = KeyCode::Char(ch.to_ascii_uppercase());
                mods.remove(KeyModifiers::SHIFT);
            }
        }
        Self(code, mods)
    }

    fn parse(text: &str) -> Option<Self> {
        use KeyCode::*;
        let mut parts = text.split('+');
        let main = parts.next_back()?;
        let mut mods = KeyModifiers::NONE;
        for prefix in parts {
            let flag = match prefix.to_ascii_lowercase().as_str() {
                "ctrl" => KeyModifiers::CONTROL,
                "alt" => KeyModifiers::ALT,
                "shift" => KeyModifiers::SHIFT,
                _ => return None,
            };
            if mods.contains(flag) {
                return None;
            }
            mods.insert(flag);
        }
        let code = match main.to_ascii_lowercase().as_str() {
            "up" => Up,
            "down" => Down,
            "left" => Left,
            "right" => Right,
            "pageup" => PageUp,
            "pagedown" => PageDown,
            "home" => Home,
            "end" => End,
            "tab" => Tab,
            "backtab" => BackTab,
            "esc" => Esc,
            "enter" => Enter,
            "delete" => Delete,
            "backspace" => Backspace,
            "space" => Char(' '),
            "plus" => Char('+'),
            "comma" => Char(','),
            s if main.chars().count() == 1 && !s.chars().any(char::is_control) => {
                Char(main.chars().next()?)
            }
            s => F(s
                .strip_prefix('f')?
                .parse()
                .ok()
                .filter(|n| (1..=24).contains(n))?),
        };
        Some(Self::new(code, mods))
    }

    fn label(&self) -> String {
        let mut prefix = String::new();
        for (flag, name) in [
            (KeyModifiers::CONTROL, "Ctrl+"),
            (KeyModifiers::ALT, "Alt+"),
            (KeyModifiers::SHIFT, "Shift+"),
        ] {
            if self.1.contains(flag) {
                prefix.push_str(name);
            }
        }
        let name = match self.0 {
            KeyCode::Char(' ') => "Space".into(),
            KeyCode::Char(c) => c.to_string(),
            KeyCode::F(n) => format!("F{n}"),
            code => format!("{code:?}"),
        };
        prefix + &name
    }
}

/// Bindings for the session and deployment demos, independent of layout.
#[derive(Clone, Debug)]
pub struct Shortcuts {
    bindings: Keymap<(Scope, Chord), Shortcut>,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self::parse(&[]).expect("valid catalog defaults")
    }
}

impl Shortcuts {
    /// Apply simultaneous replacements such as `["next=j", "previous=k"]`.
    /// Commas separate aliases. `none` removes an action. Ambiguous keys
    /// in the same scope are rejected before opening the terminal.
    pub fn parse(overrides: &[&str]) -> Result<Self, String> {
        let mut specs = DEFAULTS.to_vec();
        for arg in overrides {
            let Some((name, keys)) = arg.split_once('=') else {
                return Err(format!("--bind {arg} needs action=key"));
            };
            let Some(spec) = specs.iter_mut().find(|(n, _, _)| *n == name) else {
                return Err(format!("unknown live action '{name}'"));
            };
            spec.2 = keys;
        }
        let mut bindings: Keymap<(Scope, Chord), Shortcut> = Keymap::new();
        for (name, action, spec) in specs {
            if spec == "none" {
                continue;
            }
            for raw in spec.split(',') {
                let key =
                    Chord::parse(raw).ok_or_else(|| format!("invalid key '{raw}' for {name}"))?;
                let scope = action.scope();
                for other in [Scope::Global, Scope::Browser, Scope::Input] {
                    if scope != Scope::Global && other != Scope::Global && scope != other {
                        continue;
                    }
                    if let Some(prev) = bindings.get(&(other, key.clone())) {
                        return Err(format!("{raw} is bound to both {} and {name}", prev.name()));
                    }
                }
                bindings.bind((scope, key), action);
            }
        }
        Ok(Self { bindings })
    }

    pub(super) fn resolve(&self, event: KeyEvent, input: bool) -> Option<Shortcut> {
        if event.kind == KeyEventKind::Release {
            return None;
        }
        let chord = Chord::new(event.code, event.modifiers);
        let scope = if input { Scope::Input } else { Scope::Browser };
        for target in [Scope::Global, scope] {
            if let Some(action) = self.bindings.get(&(target, chord.clone())) {
                return Some(*action);
            }
        }
        if let Chord(KeyCode::Char(c), mods) = chord {
            if input && mods.is_empty() && !c.is_control() {
                return Some(Edit(Key::Char(c)));
            }
        }
        None
    }

    // A retired host binding must not silently turn into an edit command.
    // Pass through only keys that never served the host in this context.
    pub(super) fn preset_key(event: KeyEvent) -> bool {
        static DEFAULTS: std::sync::OnceLock<Shortcuts> = std::sync::OnceLock::new();
        event.kind != KeyEventKind::Release
            && !matches!(event.code, KeyCode::F(_))
            && DEFAULTS
                .get_or_init(Self::default)
                .resolve(event, true)
                .is_none()
    }

    pub(super) fn label(&self, action: Shortcut) -> String {
        self.bindings
            .keys_for(&action)
            .next()
            .map_or_else(|| "off".to_owned(), |(_, chord)| chord.label())
    }
}
