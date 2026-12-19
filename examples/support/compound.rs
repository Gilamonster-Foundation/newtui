//! Both examples use the same driver. Only the field tree and host data change.
use super::Scenario;
use newtui::components::compound_picker::{
    Catalogs, CompoundPicker, CompoundResult, CompoundSpec, FieldSpec, Selections,
};
use newtui::components::dialer::DialerSpec;
use newtui::components::picker::{PickerCatalog, PickerChoice, PickerSpec};
use newtui::{Component, Key, WidgetOutput};

fn catalog(rows: &[(&str, &str)]) -> PickerCatalog {
    PickerCatalog::new(rows.iter().map(|&(id, label)| PickerChoice::new(id, label))).unwrap()
}

fn values(rows: &[(&str, &str)]) -> Selections {
    rows.iter().map(|&(a, b)| (a.into(), b.into())).collect()
}

fn pair(scenario: Scenario) -> CompoundPicker {
    let spec = CompoundSpec::new(
        "pair",
        "Pair",
        vec![
            PickerSpec::new("lead", "Lead", "leads").into(),
            PickerSpec::new("helper", "Sidekick", "helpers").into(),
            FieldSpec::from(DialerSpec::new("effort", "Effort", "levels"))
                .visible_when("lead", "orion"),
        ],
    );
    let mut helpers = vec![
        PickerChoice::new("swift", "Swift"),
        PickerChoice::new("finch", "Finch"),
        PickerChoice::new("wren", "Wren"),
    ];
    match scenario {
        Scenario::Empty => helpers.clear(),
        Scenario::Error => helpers
            .iter_mut()
            .for_each(|h| h.disabled = Some("offline".into())),
        Scenario::Long => helpers.extend(
            (1..=20).map(|i| PickerChoice::new(format!("extra-{i}"), format!("Sidekick {i}"))),
        ),
        _ => {}
    }
    let catalogs = Catalogs::from([
        (
            "leads".into(),
            catalog(&[("atlas", "Atlas"), ("orion", "Orion")]),
        ),
        ("helpers".into(), PickerCatalog::new(helpers).unwrap()),
        (
            "levels".into(),
            catalog(&[("low", "Low"), ("mid", "Medium"), ("high", "High")]),
        ),
    ]);
    CompoundPicker::new(
        spec,
        catalogs,
        values(&[("lead", "orion"), ("helper", "swift"), ("effort", "mid")]),
    )
    .unwrap()
}

fn site() -> CompoundPicker {
    let advanced = CompoundSpec::new(
        "advanced",
        "Advanced",
        vec![DialerSpec::new("replicas", "Replicas", "counts").into()],
    );
    let spec = CompoundSpec::new(
        "site",
        "Deployment",
        vec![
            PickerSpec::new("region", "Region", "regions").into(),
            FieldSpec::from(PickerSpec::new("zone", "Zone", "")).source_by(
                "region",
                values(&[("east", "east_zones"), ("west", "west_zones")]),
            ),
            FieldSpec::from(advanced).visible_when("region", "west"),
        ],
    );
    let catalogs = Catalogs::from([
        (
            "regions".into(),
            catalog(&[("east", "East"), ("west", "West")]),
        ),
        (
            "east_zones".into(),
            catalog(&[("east-a", "East A"), ("east-b", "East B")]),
        ),
        (
            "west_zones".into(),
            catalog(&[("west-a", "West A"), ("west-b", "West B")]),
        ),
        (
            "counts".into(),
            catalog(&[("one", "One"), ("two", "Two"), ("three", "Three")]),
        ),
    ]);
    CompoundPicker::new(
        spec,
        catalogs,
        values(&[("region", "east"), ("zone", "east-a"), ("replicas", "two")]),
    )
    .unwrap()
}

#[derive(Clone, Debug)]
pub struct CompoundPreview {
    form: CompoundPicker,
    scenario: Scenario,
    deployment: bool,
}

impl CompoundPreview {
    pub fn new(scenario: Scenario) -> Self {
        Self {
            form: pair(scenario),
            scenario,
            deployment: false,
        }
    }

    pub fn title(&self) -> &'static str {
        if self.deployment {
            "Deployment"
        } else {
            "Pair"
        }
    }

    pub fn finished(&self) -> bool {
        self.form.result().is_some()
    }

    pub fn handle(&mut self, key: Key) {
        match key {
            Key::Ctrl('g') => self.deployment = !self.deployment,
            Key::Ctrl('r') => {}
            _ => {
                self.form.handle(key);
                return;
            }
        }
        self.form = if self.deployment {
            site()
        } else {
            pair(self.scenario)
        };
    }

    pub fn status(&self) -> String {
        let verb = match self.form.result() {
            Some(CompoundResult::Cancelled) => return "Cancelled   No changes applied".into(),
            Some(CompoundResult::Accepted(_)) => "Applied",
            None => "Preview",
        };
        let fields = if self.deployment {
            ["region", "zone", "replicas"]
        } else {
            ["lead", "helper", "effort"]
        };
        let ids = fields
            .iter()
            .filter(|id| self.form.active(id))
            .map(|id| self.form.candidate_id(id).unwrap_or("—"))
            .collect::<Vec<_>>();
        format!("{verb}   {}", ids.join(" · "))
    }

    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        self.form.output(width, height)
    }
}
