//! A small host with two independent menus and a three-stop density dial.
//! Only this host knows what an extension means or how to apply a whole draft.

use super::Scenario;
use newtui::components::picker::{
    picker_row, Picker, PickerCatalog, PickerChoice, PickerField, PickerSpec,
};
use newtui::{Flow, Key, WidgetOutput};

const DENSITIES: [(&str, &str); 3] = [
    ("compact", "Compact"),
    ("mid", "Comfortable"),
    ("wide", "Spacious"),
];
const FIELDS: [&str; 3] = ["Theme", "Language", "Density"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Applied {
        theme: String,
        language: String,
        density: &'static str,
    },
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct PickerPreview {
    menus: [Picker; 2],
    density: usize,
    focus: usize,
    outcome: Option<Outcome>,
}

fn languages(scenario: Scenario) -> PickerCatalog {
    let mut choices = Vec::new();
    for (id, name, group) in [
        ("rb", "Ruby", "Recent"),
        ("rs", "Rust", "Recent"),
        ("py", "Python", "More"),
        ("go", "Go", "More"),
        ("js", "JavaScript", "More"),
        ("ts", "TypeScript", "More"),
    ] {
        let mut item = PickerChoice::new(id, name);
        item.group = Some(group.into());
        item.badge = Some(format!(".{id}"));
        item.terms.push(id.into());
        if scenario == Scenario::Error || id == "go" {
            item.disabled = Some("not installed".into());
        }
        choices.push(item);
    }
    if scenario == Scenario::Long {
        choices.extend((1..=50).map(|i| {
            PickerChoice::new(
                format!("extra-{i}"),
                format!("Example language with a long name {i}"),
            )
        }));
    }
    if scenario == Scenario::Empty {
        choices.clear();
    }
    PickerCatalog::new(choices).unwrap()
}

impl PickerPreview {
    pub fn new(scenario: Scenario) -> Self {
        let themes = PickerCatalog::new([
            PickerChoice::new("solar", "Solar"),
            PickerChoice::new("dusk", "Dusk"),
            PickerChoice::new("mist", "Mist"),
        ])
        .unwrap();
        let theme = Picker::new(
            PickerSpec::new("theme", "Theme", "themes"),
            themes,
            Some("solar".into()),
            None,
        );
        let lang = Picker::new(
            PickerSpec {
                viewport: 4,
                ..PickerSpec::new("language", "Language", "languages")
            },
            languages(scenario),
            Some("rb".into()),
            None,
        );
        let mut host = Self {
            menus: [theme, lang],
            density: 1,
            focus: 0,
            outcome: None,
        };
        host.focus(usize::from(scenario != Scenario::Normal));
        host
    }

    fn focus(&mut self, next: usize) {
        for p in &mut self.menus {
            p.collapse();
        }
        self.focus = next;
        if let Some(menu) = self.menus.get_mut(next) {
            menu.open();
        }
    }

    pub fn outcome(&self) -> Option<&Outcome> {
        self.outcome.as_ref()
    }

    pub fn handle(&mut self, key: Key) -> Flow {
        if self.outcome.is_some() {
            return Flow::Stay;
        }
        match key {
            Key::Tab => self.focus((self.focus + 1) % FIELDS.len()),
            Key::BackTab => self.focus((self.focus + FIELDS.len() - 1) % FIELDS.len()),
            Key::Esc if self.menus.iter().any(Picker::expanded) => {
                self.menus[self.focus].collapse()
            }
            Key::Esc => {
                for p in &mut self.menus {
                    p.discard();
                }
                self.density = 1;
                self.outcome = Some(Outcome::Cancelled);
                return Flow::Close(false);
            }
            Key::Enter => {
                if let Some(index) = self.menus.iter().position(|p| !p.valid()) {
                    self.focus(index);
                    return Flow::Stay;
                }
                self.outcome = Some(Outcome::Applied {
                    theme: self.menus[0].candidate_id().unwrap().into(),
                    language: self.menus[1].candidate_id().unwrap().into(),
                    density: DENSITIES[self.density].0,
                });
                for p in &mut self.menus {
                    p.collapse();
                }
                return Flow::Close(true);
            }
            Key::Left if self.focus == 2 => self.density = self.density.saturating_sub(1),
            Key::Right if self.focus == 2 => {
                self.density = (self.density + 1).min(DENSITIES.len() - 1)
            }
            _ => {
                if let Some(p) = self.menus.get_mut(self.focus) {
                    p.browse(key);
                }
            }
        }
        Flow::Stay
    }

    pub fn status(&self) -> String {
        match &self.outcome {
            Some(Outcome::Applied {
                theme,
                language,
                density,
            }) => format!("Applied   {theme} · {language} · {density}"),
            Some(Outcome::Cancelled) => "Cancelled   No changes applied".into(),
            None => {
                let theme = self.menus[0].candidate_id().unwrap_or("—");
                let lang = self.menus[1]
                    .candidate()
                    .map_or_else(|| "—".into(), |c| format!("{} · .{}", c.label, c.id));
                format!("Preview   {theme} · {lang} · {}", DENSITIES[self.density].1)
            }
        }
    }

    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        let dial = format!(
            "Density {}{} {}",
            "■".repeat(self.density + 1),
            "□".repeat(DENSITIES.len() - self.density - 1),
            DENSITIES[self.density].1
        );
        let fields = [
            PickerField::Picker(&self.menus[0]),
            PickerField::Picker(&self.menus[1]),
            PickerField::Summary {
                text: &dial,
                width: 23,
            },
        ];
        let next = FIELDS[(self.focus + 1) % FIELDS.len()];
        let escape = if self.menus.iter().any(Picker::expanded) {
            "collapse"
        } else {
            "cancel"
        };
        let edit = if self.focus == 2 {
            "←→ adjust"
        } else {
            "↑↓ browse  ←→ inspect"
        };
        let help = if self.outcome.is_some() {
            "F4 restart".into()
        } else if width < 54 {
            format!("Esc {escape}  Tab {next}  Enter")
        } else {
            format!("{edit}  Tab {next}  Enter apply  Esc {escape}")
        };
        picker_row(&fields, self.focus, width, height, &help)
    }
}
