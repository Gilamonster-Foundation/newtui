//! Inputs for the six live examples. Colors are chosen separately by the recorder.
use super::fixtures::{PickerPreview, Scenario};
use newtui::components::picker::{
    picker_row, Picker, PickerCatalog, PickerChoice, PickerField, PickerResult, PickerSpec,
};
use newtui::{Component, Key, WidgetOutput};

fn cities() -> PickerCatalog {
    PickerCatalog::new(
        [
            ("LIS", "Lisbon", "Europe"),
            ("LYS", "Lyon", "Europe"),
            ("MAD", "Madrid", "Europe"),
            ("BOS", "Boston", "Americas"),
            ("LIM", "Lima", "Americas"),
            ("YUL", "Montréal", "Americas"),
            ("KIX", "Osaka", "Asia"),
            ("ICN", "Seoul", "Asia"),
        ]
        .map(|(id, label, group)| PickerChoice {
            group: Some(group.into()),
            badge: Some(id.into()),
            terms: vec![id.into()],
            ..PickerChoice::new(id, label)
        }),
    )
    .unwrap()
}

fn rooms(booked: bool) -> PickerCatalog {
    let mut studio = PickerChoice::new("studio", "Studio");
    if booked {
        studio.disabled = Some("just booked".into());
    }
    PickerCatalog::new([
        PickerChoice::new("hall", "Main hall"),
        studio,
        PickerChoice::new("loft", "Loft"),
    ])
    .unwrap()
}

pub(super) enum Scene {
    Editor(PickerPreview),
    Single(Picker),
    Route {
        ends: [Picker; 2],
        focus: usize,
        applied: Option<bool>,
    },
}

impl Scene {
    pub(super) fn new(index: usize) -> Self {
        let city = |label: &str, catalog, id: &str| {
            Picker::new(
                PickerSpec {
                    viewport: 4,
                    ..PickerSpec::new(label, label, "cities")
                },
                catalog,
                Some(id.into()),
                None,
            )
        };
        match index {
            0 => Self::Editor(PickerPreview::new(Scenario::Normal)),
            1 => Self::Single(city("Airport", cities(), "LIS")),
            2 => {
                let shared = cities();
                let mut to = city("To", shared.clone(), "BOS");
                to.collapse();
                Self::Route {
                    ends: [city("From", shared, "LIS"), to],
                    focus: 0,
                    applied: None,
                }
            }
            3 => Self::Editor(PickerPreview::new(Scenario::Narrow)),
            4 => Self::Single(Picker::new(
                PickerSpec::new("room", "Room", "rooms"),
                rooms(false),
                Some("hall".into()),
                None,
            )),
            _ => {
                let mut deferred = PickerChoice::new("later", "Deferred");
                deferred.disabled = Some("closed".into());
                let priorities = PickerCatalog::new([
                    PickerChoice::new("low", "Low"),
                    deferred,
                    PickerChoice::new("normal", "Normal"),
                    PickerChoice::new("high", "High"),
                ])
                .unwrap();
                Self::Single(Picker::new(
                    PickerSpec {
                        search: None,
                        ..PickerSpec::new("priority", "Priority", "priorities")
                    },
                    priorities,
                    Some("low".into()),
                    None,
                ))
            }
        }
    }

    pub(super) fn finished(&self) -> bool {
        match self {
            Self::Editor(host) => host.outcome().is_some(),
            Self::Single(p) => p.result().is_some(),
            Self::Route { applied, .. } => applied.is_some(),
        }
    }

    pub(super) fn handle(&mut self, key: Key) {
        if self.finished() {
            return;
        }
        match self {
            Self::Editor(host) => {
                host.handle(key);
            }
            Self::Single(p) if p.spec().id == "room" && key == Key::Ctrl('r') => {
                p.refresh(rooms(true))
            }
            Self::Single(p) => {
                p.handle(key);
            }
            Self::Route {
                ends,
                focus,
                applied,
            } => match key {
                Key::Tab | Key::BackTab => {
                    ends[*focus].collapse();
                    *focus = 1 - *focus;
                    ends[*focus].open();
                }
                Key::Esc if ends[*focus].expanded() => ends[*focus].collapse(),
                Key::Esc => {
                    for p in ends {
                        p.discard();
                    }
                    *applied = Some(false);
                }
                Key::Enter
                    if ends.iter().all(Picker::valid)
                        && ends[0].candidate_id() != ends[1].candidate_id() =>
                {
                    ends[*focus].collapse();
                    *applied = Some(true);
                }
                _ => {
                    ends[*focus].browse(key);
                }
            },
        }
    }

    pub(super) fn status(&self) -> String {
        match self {
            Self::Editor(host) => host.status(),
            Self::Single(p) => match p.result() {
                Some(PickerResult::Accepted(id)) => format!("Applied   {id}"),
                Some(PickerResult::Cancelled) => "Cancelled   No changes applied".into(),
                None => p.candidate().map_or_else(
                    || "Waiting for a selection".into(),
                    |c| format!("Preview   {} · {}", c.label, c.id),
                ),
            },
            Self::Route { ends, applied, .. } => {
                let [from, to] = ends.each_ref().map(|p| p.candidate_id().unwrap_or("—"));
                match applied {
                    Some(false) => "Cancelled   No changes applied".into(),
                    Some(true) => format!("Applied   {from} → {to}"),
                    None if from == to => "Choose two different airports".into(),
                    None => format!("Route   {from} → {to}"),
                }
            }
        }
    }

    pub(super) fn output(&self, width: usize, height: usize) -> WidgetOutput {
        match self {
            Self::Editor(host) => host.output(width, height),
            Self::Single(p) => p.output(width, height),
            Self::Route { ends, focus, .. } => {
                let fields = ends.each_ref().map(PickerField::Picker);
                let help = if self.finished() {
                    "F4 restart"
                } else if ends[*focus].expanded() {
                    "↑↓ browse  Tab switch  Enter apply  Esc collapse"
                } else {
                    "↑↓ reopen  Tab switch  Enter apply  Esc cancel"
                };
                picker_row(&fields, *focus, width, height, help)
            }
        }
    }
}
