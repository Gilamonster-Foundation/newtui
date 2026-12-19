use super::Scenario;
use newtui::components::doc_tabs::DocTabs;
use newtui::{doc_strip, Component, Flow, Key, Run, Tone, WidgetLine, WidgetOutput};

/// Host fixture for the metadata alone. The Markdown example adds real bodies.
pub struct Documents(DocTabs);

impl Documents {
    pub fn new(scenario: Scenario) -> Self {
        let mut tabs = DocTabs::default();
        if scenario != Scenario::Empty {
            tabs.open("log", "Log");
            tabs.open("plan", "Plan");
            tabs.set_dirty("plan", true);
            tabs.external_change("plan");
            tabs.open(
                "ops",
                if scenario == Scenario::Long {
                    "Deployment checklist for the afternoon rollout"
                } else {
                    "Ops"
                },
            );
            tabs.set_dirty("ops", true);
            tabs.handle(Key::Ctrl('e'));
            if scenario == Scenario::Error {
                tabs.handle(Key::Ctrl('w'));
            }
            tabs.take_events();
        }
        Self(tabs)
    }

    pub fn handle(&mut self, key: Key) -> bool {
        let flow = self.0.handle(key);
        self.0.take_events();
        flow == Flow::Close(false)
    }

    pub fn confirming(&self) -> bool {
        self.0.confirming()
    }

    pub fn status(&self) -> String {
        self.0.view().footer
    }

    pub fn output(&self, width: usize, height: usize) -> WidgetOutput {
        let mut out = doc_strip(&self.0, width);
        let view = self.0.view();
        let mut add = |s: &str, tone| {
            let text: String = s
                .chars()
                .chain(std::iter::repeat(' '))
                .take(width)
                .collect();
            out.lines.push(WidgetLine::new(vec![Run::new(text, tone)]));
        };
        add("", Tone::Plain);
        if let Some(i) = view.selected() {
            let row = &view.rows[i];
            add(
                &format!("{}   {}   {}", row.label, row.value, row.note),
                Tone::Label,
            );
            add("* unsaved    ! changed externally", Tone::Muted);
        }
        if self.0.confirming() {
            add("Discard unsaved changes?", Tone::Critical);
            add("Enter discards. Esc keeps.", Tone::Caution);
        } else {
            add(&view.footer, Tone::Accent);
        }
        out.lines.resize_with(height, || {
            WidgetLine::new(vec![Run::new(" ".repeat(width), Tone::Plain)])
        });
        out
    }
}
