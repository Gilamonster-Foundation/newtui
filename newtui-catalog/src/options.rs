//! Small deterministic command line; selecting a fixture never contacts a service.

use crate::fixtures::{BspPreview, DiffPreview, Kind, Scenario};
use crate::live::{Definition, Shortcuts};
use newtui::{editor::Edit, DiffGeometry, Key};

pub const HELP: &str = "newtui-catalog — Shawn's custom TUI widgets\n\n\
Usage: newtui-catalog [--item NAME] [--scenario NAME] [--theme NAME] [--width N]\n\n\
  --item       settings_panel, sparkline, butterfly, butterfly_history, heat_meter, gauge, bar, core_grid, machine_card, checklist, diff, bsp, modal, frame, linked_panes, fold_list, picker, dialer, compound_picker, doc_tabs, accordion\n\
               Use --item recursive_accordion to open the full-screen Accordion demo.\n\
               Use --item live_session or --item deployment for the two-layout tour.\n\
  --layout     Load a local JSON or YAML demo definition instead of a built-in item\n\
  --runbook    Load a local Markdown runbook with explicit layout markers\n\
  --ascii      Start the session or deployment tour with ASCII handles\n\
  --scenario   normal, narrow, empty, error, long\n\
  --theme      dark, light\n\
  --width      Preview content columns, 1..200 (narrow starts at 8)\n\
  --item editor   Try three independently editable form fields beside a session\n\
  --editor     Emacs (default), nano or vi for the live prompt and deployment filter\n\
  --bind       Live shortcut action=key, repeatable (next=j, previous=k, pause=Ctrl+p)\n\
  --animate    Advance synthetic numeric samples every 250 ms\n\
  --geometry   Diff layout: unified, split, stat\n\
  --row-offset / --column-offset   Diff source window, starting at 0\n\
  --expanded   Expand all diff context runs\n\
  --ratio      BSP root ratio; finite values clamp to 0.1..0.9\n\
  --shrunk     Start the BSP fixture at half its available width\n\
  --list       Print shipped item IDs without opening a terminal\n\
  --help       Show this help\n\n\
Browse: arrows select/resize, / search, Enter interact, f fixture, t theme, r reset.\n\
Interact: F1 returns to catalog; Esc goes to the component. F2 fixture, F3 theme, F4 reset.\n\
Diff: g layout, e context, n notice, up/down rows, Shift-left/right columns, Home reset scroll.\n\
BSP: Tab divider, up/down ratio, s shrink/restore, x reject NaN, Home reset geometry.\n\
Modal: Shift-up/down or +/- height from the granted rows, z zoom/restore.\n\
Linked panes: up/down/Page/Home/End cursor, Tab/BackTab focus, l mode, Esc cancel.\n\
Fold list: arrows/Page/Home/End scroll then move, Tab item, Space fold, a/d live output, Esc cancel.\n\
Picker: type to search, Tab changes fields, Enter applies, Esc collapses then cancels.\n\
Dialer: Up/Down changes fields, Left/Right adjusts, Enter applies both, Esc cancels.\n\
Compound Picker: Tab changes fields, Enter opens or applies, Esc backs out, Ctrl-G switches examples.\n\
Accordion: c opens the recursive demo. Use i to enter a section, Esc to go back or F1 for the catalog.\n\
Numeric pieces: Space live/pause, . single step, r reset. Animated BSP: n data/geometry.\n\
Ctrl-C exits by default. All examples use deterministic local data.\n";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    pub item: Kind,
    pub recursive: bool,
    pub live: Option<Definition>,
    pub live_keys: Shortcuts,
    pub live_editor: Edit,
    pub fields: bool,
    pub scenario: Scenario,
    pub theme: Theme,
    pub width: u16,
    pub animate: bool,
    pub ascii: bool,
    pub diff: DiffPreview,
    pub bsp: BspPreview,
    pub list: bool,
    pub help: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            item: Kind::Settings,
            recursive: false,
            live: None,
            live_keys: Shortcuts::default(),
            live_editor: Edit::default(),
            fields: false,
            scenario: Scenario::Normal,
            theme: Theme::Dark,
            width: 48,
            animate: false,
            ascii: false,
            diff: DiffPreview::default(),
            bsp: BspPreview::default(),
            list: false,
            help: false,
        }
    }
}

impl Options {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        let mut args = args.into_iter();
        let mut shortcuts = Vec::new();
        let mut explicit_width = false;
        let mut shrunk = false;
        while let Some(flag) = args.next() {
            if flag == "--editor" {
                let value = args
                    .next()
                    .ok_or_else(|| "--editor needs emacs, nano or vi".to_owned())?;
                options.live_editor = match value.to_ascii_lowercase().as_str() {
                    "emacs" => Edit::Emacs,
                    "nano" => Edit::Nano,
                    "vi" | "vim" => Edit::Vi,
                    _ => {
                        return Err(format!(
                            "unknown editor '{value}', expected emacs, nano or vi"
                        ))
                    }
                };
                continue;
            }
            if flag == "--bind" {
                shortcuts.push(
                    args.next()
                        .ok_or_else(|| "--bind needs action=key".to_string())?,
                );
                continue;
            }
            if flag == "--ascii" {
                options.ascii = true;
                continue;
            }
            if flag == "--animate" {
                options.animate = true;
                continue;
            }
            if flag == "--help" || flag == "-h" {
                options.help = true;
                continue;
            }
            if flag == "--list" {
                options.list = true;
                continue;
            }
            if flag == "--expanded" {
                options.diff.expanded = true;
                continue;
            }
            if flag == "--shrunk" {
                shrunk = true;
                continue;
            }
            if !matches!(
                flag.as_str(),
                "--item"
                    | "--layout"
                    | "--runbook"
                    | "--scenario"
                    | "--theme"
                    | "--width"
                    | "--geometry"
                    | "--row-offset"
                    | "--column-offset"
                    | "--ratio"
            ) {
                return Err(format!("unknown option `{flag}`"));
            }
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--item" | "--layout" | "--runbook" => {
                    options.recursive = value == "recursive_accordion";
                    options.fields = flag == "--item" && value == "editor";
                    options.live = match (flag.as_str(), value.as_str()) {
                        ("--layout", path) => Some(Definition::read(path)?),
                        ("--runbook", path) => Some(Definition::read_runbook(path)?),
                        (_, "live_session" | "editor") => Some(Definition::session()),
                        (_, "deployment") => Some(Definition::deployment()),
                        _ => None,
                    };
                    options.item = if options.recursive || options.live.is_some() {
                        Kind::Accordion
                    } else {
                        Kind::from_name(&value)
                            .ok_or_else(|| format!("unknown item `{value}`; use --list"))?
                    };
                }
                "--scenario" => {
                    options.scenario = Scenario::parse(&value)
                        .ok_or_else(|| format!("unknown scenario `{value}`"))?
                }
                "--theme" => {
                    options.theme = match value.as_str() {
                        "dark" => Theme::Dark,
                        "light" => Theme::Light,
                        _ => return Err(format!("unknown theme `{value}`")),
                    }
                }
                "--width" => {
                    options.width = value
                        .parse::<u16>()
                        .ok()
                        .filter(|width| (1..=200).contains(width))
                        .ok_or_else(|| "--width must be an integer from 1 to 200".to_string())?;
                    explicit_width = true;
                }
                "--geometry" => {
                    options.diff.geometry = match value.as_str() {
                        "unified" => DiffGeometry::Unified,
                        "split" => DiffGeometry::Split,
                        "stat" => DiffGeometry::Stat,
                        _ => return Err(format!("unknown diff geometry `{value}`")),
                    };
                }
                "--row-offset" | "--column-offset" => {
                    let offset = value
                        .parse::<usize>()
                        .map_err(|_| format!("{flag} must be a nonnegative integer"))?;
                    if flag == "--row-offset" {
                        options.diff.row_offset = offset;
                    } else {
                        options.diff.column_offset = offset;
                    }
                }
                "--ratio" => {
                    let ratio = value
                        .parse::<f32>()
                        .ok()
                        .filter(|ratio| ratio.is_finite())
                        .ok_or_else(|| "--ratio must be a finite number".to_string())?;
                    options.bsp.set_ratio(ratio);
                }
                _ => unreachable!(),
            }
        }
        if options.scenario == Scenario::Narrow && !explicit_width {
            options.width = 8;
        }
        if shrunk {
            options.bsp.handle(Key::Char('s'));
        }
        options.live_keys =
            Shortcuts::parse(&shortcuts.iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        Options::parse(args.iter().map(ToString::to_string))
    }

    #[test]
    fn bsp_arguments_bound_ratios_and_select_a_deterministic_size() {
        let options = parse(&["--item", "bsp", "--ratio", "0.7", "--shrunk", "--shrunk"]).unwrap();
        assert_eq!(options.item, Kind::Bsp);
        assert_eq!(options.bsp.ratio().to_bits(), 0.7_f32.to_bits());
        assert_eq!(options.bsp.size_name(), "half width");
        assert_eq!(
            parse(&["--ratio", "3"]).unwrap().bsp.ratio().to_bits(),
            0.9_f32.to_bits()
        );
        for value in ["NaN", "inf", "-inf", "not-a-number"] {
            assert!(parse(&["--ratio", value])
                .unwrap_err()
                .contains("finite number"));
        }
        assert!(parse(&["--ratio"]).unwrap_err().contains("needs a value"));
    }

    #[test]
    fn deterministic_selection_and_narrow_override() {
        let options =
            parse(&["--item", "bar", "--scenario", "narrow", "--theme", "light"]).unwrap();
        assert_eq!(
            (options.item, options.scenario, options.theme, options.width),
            (Kind::Bar, Scenario::Narrow, Theme::Light, 8)
        );
        assert_eq!(
            parse(&["--width", "3", "--scenario", "narrow"])
                .unwrap()
                .width,
            3
        );
        assert_eq!(parse(&["--item", "settings"]).unwrap().item, Kind::Settings);
        let diff = parse(&[
            "--item",
            "diff",
            "--geometry",
            "split",
            "--expanded",
            "--row-offset",
            "2",
            "--column-offset",
            "4",
        ])
        .unwrap();
        assert_eq!(diff.item, Kind::Diff);
        assert_eq!(
            diff.diff,
            DiffPreview {
                geometry: DiffGeometry::Split,
                row_offset: 2,
                column_offset: 4,
                expanded: true
            }
        );
        for (name, geometry) in [
            ("unified", DiffGeometry::Unified),
            ("stat", DiffGeometry::Stat),
        ] {
            assert_eq!(
                parse(&["--item", "diff", "--geometry", name])
                    .unwrap()
                    .diff
                    .geometry,
                geometry
            );
        }
    }

    #[test]
    fn invalid_capture_requests_fail_before_terminal_initialization() {
        for args in [
            &["--item", "unknown"][..],
            &["--geometry", "stacked"],
            &["--row-offset", "-1"],
            &["--column-offset", "x"],
            &["--theme", "rainbow"],
            &["--scenario", "random"],
            &["--width", "0"],
            &["--width", "201"],
            &["--width", "x"],
            &["--item"],
            &["--unknown"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
        assert!(parse(&["--help"]).unwrap().help);
        assert!(parse(&["--list"]).unwrap().list);
    }
}
