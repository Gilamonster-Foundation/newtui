use newtui::{
    components::doc_tabs::{ExternalChange, Mode},
    Key,
};
use newtui_markdown::{MarkdownTabs, Save};
use std::collections::BTreeMap;

const RUNBOOK: &str = "# Edge rollout\n\nMove **one region** at a time. Watch the error budget.\n\n## Preflight\n\n1. Compare the candidate with `stable`.\n2. Shift 5% of traffic to the canary.\n3. Hold for ten minutes and check the p95.\n\n> Roll back if error rate exceeds 1%.";
const NOTES: &str = "# Shift notes\n\n| Region | Traffic | Status |\n| --- | --- | --- |\n| West | 5% | Watching |\n| North | 0% | Ready |\n\nNext review at **18:30 UTC**.";
const UNDO: &str = "# Rollback\n\nRoute traffic back to **stable**.\n\n- Confirm the request count recovers.\n- Record the last known good release.";

pub struct Demo {
    pub docs: MarkdownTabs,
    files: BTreeMap<String, String>,
    pub command: Option<String>,
    pub confirm_write: bool,
    pub status: String,
    revision: usize,
}

impl Default for Demo {
    fn default() -> Self {
        let mut demo = Self {
            docs: MarkdownTabs::default(),
            files: BTreeMap::from([
                ("rollout.md".into(), RUNBOOK.into()),
                ("rollback.md".into(), UNDO.into()),
                ("notes.md".into(), NOTES.into()),
            ]),
            command: None,
            confirm_write: false,
            status: String::new(),
            revision: 0,
        };
        demo.open("rollout.md");
        demo.open("rollback.md");
        demo.open("rollout.md");
        demo.status = "Runbooks loaded    /view notes.md opens the handoff".into();
        demo
    }
}

impl Demo {
    fn open(&mut self, path: &str) {
        if let Some(source) = self.files.get(path) {
            self.docs.open(path, path, source);
            self.status = format!("Opened {path}");
        } else {
            self.status = "Try /view notes.md, /view rollout.md or /view rollback.md".into();
        }
    }

    fn save(&mut self, confirmed: bool) {
        let write = |id: &str, source: &str| {
            self.files.insert(id.into(), source.into());
            Ok::<_, std::convert::Infallible>(())
        };
        let result = if confirmed {
            self.docs.overwrite(write)
        } else {
            self.docs.save(write)
        };
        match result.unwrap() {
            Save::Saved => self.status = "Saved to the in-memory workspace".into(),
            Save::Stale => self.confirm_write = true,
            _ => {}
        }
    }

    fn update(&mut self) {
        if let Some(tab) = self.docs.tabs().active() {
            self.revision += 1;
            let id = tab.id.clone();
            let source = self.files.get_mut(&id).unwrap();
            *source = format!(
                "> Operator update {}  /  Extend the observation window.\n\n{source}",
                self.revision
            );
            self.status = match self.docs.external_change(&id, source) {
                Some(ExternalChange::Conflict) => "External update blocked. Your edits are intact.",
                _ => "Reloaded the latest revision.",
            }
            .into();
        }
    }

    pub fn handle(&mut self, key: Key) -> bool {
        self.status.clear();
        if self.docs.tabs().confirming() {
            self.docs.handle(key);
            self.status = if key == Key::Enter {
                "Discarded local changes"
            } else {
                "Kept local changes"
            }
            .into();
        } else if std::mem::take(&mut self.confirm_write) {
            if key == Key::Enter {
                self.save(true);
            } else {
                self.status = "Kept both versions".into();
            }
        } else if let Some(command) = &mut self.command {
            match key {
                Key::Esc => self.command = None,
                Key::Backspace => {
                    command.pop();
                    if command.is_empty() {
                        self.command = None;
                    }
                }
                Key::Char(c) => command.push(c),
                Key::Enter => {
                    let command = self.command.take().unwrap();
                    self.open(command.strip_prefix("/view ").unwrap_or("").trim());
                }
                _ => {}
            }
        } else {
            match key {
                Key::Ctrl('s') => self.save(false),
                Key::Ctrl('r') => self.update(),
                Key::Char('/')
                    if self
                        .docs
                        .tabs()
                        .active()
                        .is_none_or(|t| t.mode == Mode::View) =>
                {
                    self.command = Some("/".into())
                }
                Key::Esc | Key::Ctrl('c') => {
                    if !self.docs.tabs().tabs().iter().any(|t| t.dirty) {
                        return true;
                    }
                    self.status =
                        "Unsaved work. Save or close each changed tab before leaving.".into();
                }
                _ => {
                    self.docs.handle(key);
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prompts_own_the_next_key_and_saves_survive_reopen() {
        let mut host = Demo::default();
        for key in [
            Key::Ctrl('e'),
            Key::Char('x'),
            Key::Ctrl('r'),
            Key::Ctrl('w'),
            Key::Ctrl('s'),
        ] {
            assert!(!host.handle(key));
        }
        assert!(!host.confirm_write && host.files["rollout.md"].starts_with('>'));
        host.handle(Key::Ctrl('s'));
        assert!(host.confirm_write);
        host.handle(Key::Esc);
        assert!(!host.handle(Key::Esc));
        assert!(host.files["rollout.md"].starts_with('>'));
        for key in [Key::Ctrl('s'), Key::Enter, Key::Ctrl('w')] {
            host.handle(key);
        }
        for c in "/view rollout.md".chars() {
            host.handle(Key::Char(c));
        }
        host.handle(Key::Enter);
        assert!(host
            .docs
            .document("rollout.md")
            .unwrap()
            .source()
            .starts_with("x#"));
        assert!(host.handle(Key::Esc));
    }
}
