//! Two independent drafts and one form-level decision.
use super::Scenario;
use newtui::components::dialer::{Dialer, DialerCatalog, DialerSpec, DialerStop};
use newtui::{Flow, Key, WidgetOutput};

pub(super) fn density() -> Dialer {
    Dialer::new(
        DialerSpec::new("density", "Density", "spacing"),
        DialerCatalog::new([
            DialerStop::new("compact", "Compact"),
            DialerStop::new("mid", "Comfortable"),
            DialerStop::new("wide", "Spacious"),
        ])
        .unwrap(),
        Some("mid".into()),
        None,
    )
}

#[derive(Clone, Debug)]
pub struct DialerPreview {
    fields: [Dialer; 2],
    focus: usize,
    outcome: Option<bool>,
}

impl DialerPreview {
    pub fn new(scenario: Scenario) -> Self {
        let verbosity = Dialer::new(
            DialerSpec::new("verbosity", "Verbosity", "detail"),
            DialerCatalog::new([
                DialerStop::new("quiet", "Quiet"),
                DialerStop::new("normal", "Normal"),
                DialerStop::new("verbose", "Verbose"),
                DialerStop::new("trace", "Trace"),
            ])
            .unwrap(),
            Some("quiet".into()),
            None,
        );
        let mut fields = [density(), verbosity];
        fields[1].set_focused(false);
        for field in &mut fields {
            let mut stops = field.stops().to_vec();
            match scenario {
                Scenario::Empty => stops.clear(),
                Scenario::Error => {
                    for stop in &mut stops {
                        stop.disabled = Some("unavailable".into());
                    }
                }
                Scenario::Long => {
                    stops.extend((1..=12).map(|i| {
                        DialerStop::new(format!("extra-{i}"), format!("Additional level {i}"))
                    }));
                }
                _ => continue,
            }
            field.refresh(DialerCatalog::new(stops).unwrap());
        }
        Self {
            fields,
            focus: 0,
            outcome: None,
        }
    }

    pub fn handle(&mut self, key: Key) -> Flow {
        if self.outcome.is_some() {
            return Flow::Stay;
        }
        let next = match key {
            Key::Tab | Key::BackTab => 1 - self.focus,
            Key::Up => 0,
            Key::Down => 1,
            Key::Esc => {
                for field in &mut self.fields {
                    field.discard();
                }
                self.outcome = Some(false);
                return Flow::Close(false);
            }
            Key::Enter if self.fields.iter().all(Dialer::valid) => {
                self.outcome = Some(true);
                return Flow::Close(true);
            }
            _ => {
                self.fields[self.focus].step(key);
                return Flow::Stay;
            }
        };
        self.fields[self.focus].set_focused(false);
        self.focus = next;
        self.fields[next].set_focused(true);
        Flow::Stay
    }

    pub fn status(&self) -> String {
        let verb = match self.outcome {
            None => "Preview",
            Some(true) => "Applied",
            Some(false) => "Cancelled",
        };
        let [density, verbosity] = self
            .fields
            .each_ref()
            .map(|d| d.candidate_id().unwrap_or("—"));
        format!("{verb}   {density} · {verbosity}")
    }

    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        let columns = self
            .fields
            .iter()
            .map(|d| d.spec().label.chars().count())
            .max()
            .unwrap_or(0);
        let fields = if height == 1 {
            &self.fields[self.focus..]
        } else {
            &self.fields[..]
        };
        WidgetOutput::new(
            fields
                .iter()
                .take(height)
                .map(|d| d.line(width, columns))
                .collect(),
        )
    }
}
