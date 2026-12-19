use super::{Picker, PickerCatalog, PickerResult};
use crate::{Component, Fingerprint, Flow, Key, Row, View};

impl Picker {
    pub(super) fn summary(&self) -> &str {
        self.candidate().map_or("—", |c| c.label.as_str())
    }

    pub(super) fn current_label(&self) -> &str {
        self.current_id()
            .map_or("—", |id| self.catalog.get(id).map_or(id, |c| &c.label))
    }

    pub(super) fn menu(&self) -> Vec<Row> {
        let window = self.window();
        let mut rows = Vec::new();
        let mut group = None;
        for (i, c) in window.choices.iter().enumerate() {
            if group != c.group.as_deref() {
                group = c.group.as_deref();
                if let Some(title) = group {
                    rows.push(Row::new("", title));
                }
            }
            let marker = if self.current_id() == Some(&c.id) {
                "*"
            } else {
                " "
            };
            let mut row = Row::new(marker, &c.label);
            row.selected = window.cursor == Some(i);
            if let Some(badge) = &c.badge {
                row.note = format!(" [{badge}]");
            }
            if let Some(reason) = &c.disabled {
                row.note.push_str(" (disabled: ");
                row.note.push_str(reason);
                row.note.push(')');
            }
            rows.push(row);
        }
        rows
    }

    pub(super) fn help(&self) -> &'static str {
        match &self.result {
            Some(PickerResult::Cancelled) => "Cancelled",
            Some(PickerResult::Accepted(_)) => "Accepted",
            None if self.expanded && self.valid() => {
                "↑↓ browse  ←→ inspect  Enter apply  Esc collapse"
            }
            None if self.expanded => "↑↓ select  Esc collapse",
            None if self.valid() => "↑↓ reopen  Enter apply  Esc cancel",
            None => "↑↓ reopen  Esc cancel",
        }
    }
}

impl Component for Picker {
    fn handle(&mut self, key: Key) -> Flow {
        if self.result.is_some() {
            return Flow::Stay;
        }
        match key {
            Key::Esc if self.expanded => self.collapse(),
            Key::Esc => {
                self.discard();
                self.result = Some(PickerResult::Cancelled);
                return Flow::Close(false);
            }
            Key::Enter => {
                if let Some(id) = self.candidate_id() {
                    self.result = Some(PickerResult::Accepted(id.to_owned()));
                    self.collapse();
                    return Flow::Close(true);
                }
            }
            _ => {
                self.browse(key);
            }
        }
        Flow::Stay
    }

    fn view(&self) -> View {
        let mut summary =
            Row::new(&self.spec.label, self.summary()).note(format!("* {}", self.current_label()));
        summary.selected = !self.expanded || !self.valid();
        let mut view = View::titled(&self.spec.label)
            .row(summary)
            .footer(self.help());
        if let Some(message) = self.message() {
            view.rows.push(Row::new("", message));
        }
        if self.expanded {
            if self.spec.search.is_some() {
                view.rows.push(Row::new("/", &self.query));
            }
            if self.top > 0 {
                view.rows.push(Row::new("↑", "More matches"));
            }
            view.rows.extend(self.menu());
            if self.matches.len() - self.top > self.limit() {
                view.rows.push(Row::new("↓", "More matches"));
            }
        }
        view
    }

    fn fingerprint(&self) -> Fingerprint {
        // Off-screen data affects future searches. Keep every optional value
        // and sequence boundary distinct, including empty host IDs and terms.
        let mut fp = Fingerprint::of_view(&self.view())
            .and(&self.spec.id)
            .and(&self.spec.source)
            .and(self.spec.viewport)
            .and(self.spec.search.is_some())
            .and(self.spec.search.unwrap_or_default())
            .and(self.expanded)
            .and(self.top)
            .and(&self.query)
            .and(self.offset);
        for value in [
            self.current_id(),
            self.draft.as_deref(),
            self.problem.as_deref(),
        ] {
            fp = optional(fp, value);
        }
        self.catalog.include_in(fp)
    }
}

fn optional(fp: Fingerprint, s: Option<&str>) -> Fingerprint {
    fp.and(s.is_some()).and(s.unwrap_or_default())
}

impl PickerCatalog {
    pub(crate) fn include_in(&self, mut fp: Fingerprint) -> Fingerprint {
        fp = fp.and(self.choices().len());
        for c in self.choices() {
            fp = fp.and(&c.id).and(&c.label).and(c.terms.len());
            for term in &c.terms {
                fp = fp.and(term);
            }
            for value in [
                c.group.as_deref(),
                c.badge.as_deref(),
                c.disabled.as_deref(),
            ] {
                fp = optional(fp, value);
            }
        }
        fp
    }
}
