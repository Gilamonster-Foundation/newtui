//! Two sets of host data, one component. A tick is a quarter second.
use super::Scenario;
use newtui::components::accordion::{Accordion, AccordionSpec, Action, Item};
use newtui::{Component, Key, Run, Tone, WidgetLine, WidgetOutput};

const TESTS: &[&str] = &[
    "Running 42 integration checks",
    "GET /health                     200 OK",
    "GET /checkout                   503 Service Unavailable",
    "expected 200, received 503",
    "  at checkout.rs:84   ·   retry budget exhausted",
    "41 passed, 1 failed",
    "Saved report to reports/integration.txt",
];
const BUILD: &[&str] = &[
    "Compiling the web service",
    "Linking release binary",
    "Built 3 targets in 12s",
];
const PACKAGE: &[&str] = &[
    "Collecting release files",
    "Writing manifest",
    "Adding web service",
    "Adding symbols",
    "Writing archive…",
    "Checking archive",
    "Uploading 32 MiB",
    "Uploading 64 MiB",
    "Upload complete",
];
const VERIFY: &[&str] = &[
    "Opening candidate",
    "Checking version",
    "Starting preview",
    "Waiting for readiness",
    "Running smoke checks",
    "All systems ready",
];
const DEPLOY: &[&str] = &[
    "Connecting to edge pool",
    "Draining traffic",
    "Replacing service",
    "Restoring traffic",
    "Checking health",
    "Waiting for metrics",
    "No new errors",
    "Finished",
];
const HOSTS: &[&str] = &["Service restarted", "Health check passed"];
const RETRY: &[&str] = &["Readiness probe timed out", "Retrying in 30 seconds"];

fn job(
    id: &str,
    title: &str,
    source: &str,
    lines: &[&str],
    elapsed: usize,
    duration: usize,
) -> Item {
    let live = elapsed < duration;
    let status = if live {
        format!("◉ {elapsed}s")
    } else {
        format!("✓ {duration}s")
    };
    let rows = (elapsed + 2).min(lines.len());
    Item::new(id, title, &status)
        .active(live)
        .detail(source, rows)
}

fn hosts() -> Accordion {
    let mut spec = AccordionSpec::new(5, 2);
    spec.follow_latest = false;
    Accordion::new(
        spec,
        [
            Item::new("sea", "Seattle", "✓ ready").detail("ok", 2),
            Item::new("ams", "Amsterdam", "✗ retry").detail("retry", 2),
            Item::new("syd", "Sydney", "✓ ready").detail("ok", 2),
        ],
    )
    .unwrap()
}

fn snapshot(scenario: Scenario, deploy: bool, t: usize, nested: usize) -> Vec<Item> {
    if scenario == Scenario::Empty {
        return vec![];
    }
    if scenario == Scenario::Error {
        return vec![Item::new("old", "Nightly build", "output expired")];
    }
    let mut jobs = if deploy {
        vec![
            Item::new("image", "Prepare image", "✓ 12s").detail("build", BUILD.len()),
            Item::new("hosts", "Canary hosts", "2 ready · 1 retry").child("pool", nested),
            job("edge", "Deploy edge pool", "deploy", DEPLOY, t, 10),
        ]
    } else {
        vec![
            Item::new("build", "Compile application", "✓ 12s").detail("build", BUILD.len()),
            Item::new("test", "Integration tests", "✗ 1 failed").detail("tests", TESTS.len()),
            job("package", "Package artifacts", "package", PACKAGE, t, 8),
        ]
    };
    let start = if deploy { 10 } else { 8 };
    if t >= start {
        jobs.push(job("smoke", "Smoke tests", "verify", VERIFY, t - start, 6));
    }
    if scenario == Scenario::Long {
        for n in 0..15 {
            jobs.insert(
                0,
                Item::new(
                    &format!("retry-{n}"),
                    "Compile application with a long summary shared across attempts",
                    "✓ done",
                )
                .detail("build", BUILD.len()),
            );
        }
    }
    jobs
}

fn tone(item: &Item) -> Tone {
    if item.active {
        Tone::Caution
    } else if matches!(item.id.as_str(), "test" | "ams") {
        Tone::Critical
    } else if item.detail.is_none() {
        Tone::Muted
    } else {
        Tone::Healthy
    }
}

fn source(item: &Item, line: usize, _width: usize) -> WidgetLine {
    let rows = match item.source() {
        Some("build") => BUILD,
        Some("tests") => TESTS,
        Some("package") => PACKAGE,
        Some("verify") => VERIFY,
        Some("deploy") => DEPLOY,
        Some("ok") => HOSTS,
        Some("retry") => RETRY,
        _ => return WidgetLine::default(),
    };
    let text = rows[line];
    let tone = if text.contains("503") || text.contains("timed out") {
        Tone::Critical
    } else {
        Tone::Plain
    };
    WidgetLine::new(vec![Run::new(text, tone)])
}

pub struct AccordionPreview {
    list: Accordion,
    hosts: Accordion,
    scenario: Scenario,
    deploy: bool,
    ticks: usize,
    paused: bool,
}

impl AccordionPreview {
    pub fn new(scenario: Scenario) -> Self {
        Self::example(scenario, false)
    }

    fn example(scenario: Scenario, deploy: bool) -> Self {
        let hosts = hosts();
        let items = snapshot(scenario, deploy, 0, hosts.total_rows());
        let mut list =
            Accordion::new(AccordionSpec::new(12, if deploy { 5 } else { 4 }), items).unwrap();
        // Reproduce a reader inspecting the prior failure while work proceeds.
        if list.items().len() > 1 {
            list.handle(Key::BackTab);
            list.handle(Key::Right);
        }
        Self {
            list,
            hosts,
            scenario,
            deploy,
            ticks: 0,
            paused: false,
        }
    }

    pub fn resize(&mut self, height: usize) {
        let cap = if self.deploy { 5 } else { 4 };
        self.hosts.resize(height.saturating_sub(1).min(5), 2);
        self.list.resize(height, cap);
        self.refresh();
    }

    fn refresh(&mut self) {
        let rows = self.hosts.total_rows().min(5);
        self.list
            .refresh(snapshot(self.scenario, self.deploy, self.ticks / 4, rows))
            .unwrap();
    }

    pub fn advance(&mut self, n: usize) -> bool {
        if self.paused || n == 0 || matches!(self.scenario, Scenario::Empty | Scenario::Error) {
            return false;
        }
        let old = self.ticks / 4;
        self.ticks = self
            .ticks
            .saturating_add(n)
            .min(4 * if self.deploy { 16 } else { 14 });
        if self.ticks / 4 == old {
            return false;
        }
        self.refresh();
        true
    }

    pub fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Char('r') => *self = Self::example(self.scenario, self.deploy),
            Key::Char('d') => *self = Self::example(self.scenario, !self.deploy),
            Key::Char('p') => self.paused = !self.paused,
            Key::Char('.') => {
                self.paused = false;
                self.advance(4);
                self.paused = true;
            }
            _ => {
                let input = if key == Key::Char('e') { Key::End } else { key };
                match self.list.dispatch(input) {
                    Action::Child { id, key } if id == "hosts" => {
                        self.hosts.handle(key);
                        self.refresh();
                    }
                    Action::Leave => return true,
                    _ => {}
                }
            }
        }
        false
    }

    pub fn click(&mut self, row: usize) {
        use newtui::components::fold_list::FoldRow;
        if let Some(FoldRow::Body { item, line, .. }) = self.list.layout().get(row) {
            if self.list.items()[*item].id == "hosts" {
                self.hosts.click(*line);
                self.refresh();
            }
        } else {
            self.list.click(row);
        }
    }

    pub fn name(&self) -> &'static str {
        if self.deploy {
            "Deployment log"
        } else {
            "CI pipeline"
        }
    }

    pub fn phase(&self) -> String {
        let state = if !self.list.items().iter().any(|i| i.active) {
            "DONE"
        } else if self.paused {
            "PAUSED"
        } else {
            "LIVE"
        };
        format!("{state}   {:02}s", self.ticks / 4)
    }

    pub fn status(&self) -> String {
        if self.list.focused_child().is_some() {
            return "Host results   ·   Tab selects a host   Enter opens   Esc returns".into();
        }
        if self.list.following() && !self.list.items().is_empty() {
            return "Following latest activity".into();
        }
        let Some(id) = self.list.selected_id() else {
            return "No retained jobs".into();
        };
        let item = self.list.items().iter().find(|it| it.id == id).unwrap();
        let (Some(rows), Some(detail)) = (self.list.window(id), &item.detail) else {
            return "Output unavailable".into();
        };
        if rows.is_empty() {
            return format!("{}   ·   Enter to open", item.summary);
        }
        if item.id == "hosts" {
            return "Canary hosts   ·   i enters host results".into();
        }
        format!(
            "{}   ·   rows {}–{} of {}",
            item.summary,
            rows.start + 1,
            rows.end,
            detail.rows
        )
    }

    pub fn output(&self, width: usize) -> WidgetOutput {
        let mut nested = None;
        self.list.output(width, tone, |item, n, w| {
            if item.source() == Some("pool") {
                let child = nested.get_or_insert_with(|| self.hosts.output(w, tone, source));
                let mut row = child.lines.get(n).cloned().unwrap_or_default();
                if self.list.focused_child().is_none() {
                    for run in &mut row.runs {
                        if run.tone == Tone::Accent {
                            run.tone = Tone::Label;
                        }
                    }
                }
                row
            } else {
                source(item, n, w)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deployment_header_clicks_reach_the_right_level() {
        let mut p = AccordionPreview::new(Scenario::Normal);
        p.handle(Key::Char('d'));
        p.click(3);
        assert!(p
            .output(68)
            .lines
            .iter()
            .any(|line| line.text().contains("probe timed out")));
        p.click(1);
        assert!(p.status().contains("Enter to open"));
        assert_eq!(p.list.window("hosts"), Some(0..0));
    }

    #[test]
    fn live_completion_and_nested_focus_use_the_real_host_data() {
        let mut p = AccordionPreview::new(Scenario::Normal);
        p.handle(Key::Down);
        let before = p.status();
        assert!(p.advance(32));
        assert_eq!(p.status(), before);
        assert_eq!(p.list.window("package"), Some(0..0));
        assert_eq!(p.list.window("smoke"), Some(0..2));
        p.handle(Key::Char('d'));
        p.handle(Key::Char('i'));
        p.handle(Key::Tab);
        p.handle(Key::Enter);
        let out = p.output(66);
        assert!(out
            .lines
            .iter()
            .any(|l| l.text().contains("probe timed out")));
        assert!(!p.handle(Key::Esc));
        assert_eq!(p.list.selected_id(), Some("hosts"));
        assert_eq!(p.list.focused_child(), None);
        assert!(p.handle(Key::Esc));
    }
}
