//! A synthetic request. No command execution, policy changes or persistence.
use newtui::components::dialer::{Dialer, DialerCatalog, DialerSpec, DialerStop};
use newtui::{Flow, Key, Run, Tone, WidgetLine, WidgetOutput};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Allow,
    Deny,
}

pub struct Review {
    scope: Dialer,
    deny_id: String,
    reviewed: bool,
    outcome: Option<Result<String, Cancelled>>,
}

#[derive(Debug, PartialEq, Eq)]
struct Cancelled;

const SCOPES: &[(&str, &str)] = &[
    ("grant-session", "Session"),
    ("grant-project", "Project"),
    ("grant-permanent", "Always"),
];

impl Default for Review {
    fn default() -> Self {
        Self::new(
            Some("grant-once"),
            SCOPES,
            "deny-request",
            Some(Action::Deny),
        )
    }
}

impl Review {
    fn new(
        once: Option<&str>,
        wider: &[(&str, &str)],
        deny_id: &str,
        default: Option<Action>,
    ) -> Self {
        let stops = once
            .into_iter()
            .map(|id| DialerStop::new(id, "Once"))
            .chain(wider.iter().map(|&(id, label)| DialerStop::new(id, label)));
        let mut scope = Dialer::new(
            DialerSpec {
                digits: true,
                ..DialerSpec::new("allow", "Allow", "scopes")
            },
            DialerCatalog::new(stops).unwrap(),
            once.map(str::to_owned),
            None,
        );
        scope.set_focused(default == Some(Action::Allow));
        Self {
            scope,
            deny_id: deny_id.into(),
            reviewed: false,
            outcome: None,
        }
    }

    pub(super) fn handle(&mut self, key: Key) -> Flow {
        if self.outcome.is_some() {
            return Flow::Stay;
        }
        match key {
            Key::Esc => {
                self.scope.discard();
                self.outcome = Some(Err(Cancelled));
                return Flow::Close(false);
            }
            Key::Enter => {
                let id = if self.scope.focused() {
                    let Some(id) = self.scope.candidate_id().filter(|_| self.reviewed) else {
                        return Flow::Stay;
                    };
                    id
                } else {
                    &self.deny_id
                };
                self.outcome = Some(Ok(id.into()));
                return Flow::Close(true);
            }
            Key::Up | Key::Down => {
                self.scope.set_focused(key == Key::Up);
                self.reviewed = false;
            }
            _ if self.scope.step(key) => self.reviewed = false,
            _ => {}
        }
        Flow::Stay
    }

    pub(super) fn status(&self) -> String {
        match &self.outcome {
            Some(Ok(id)) => format!("Simulated answer   {id}"),
            Some(Err(_)) => "Cancelled   ·   No answer".into(),
            None if self.scope.focused() && !self.reviewed => {
                "Enlarge the terminal to review the grant".into()
            }
            None if self.scope.focused() && !self.scope.valid() => {
                "←→ choose a scope    Esc cancel".into()
            }
            None if self.scope.focused() => format!(
                "↑↓ action    ←→ or 1–{} scope    Enter allow    Esc cancel",
                self.scope.stops().len()
            ),
            None => "↑↓ action    Enter deny    Esc cancel".into(),
        }
    }

    pub(super) fn output(&mut self, width: usize, height: usize) -> WidgetOutput {
        let row = |text: &str, tone| WidgetLine::new(vec![Run::new(text, tone)]);
        let mut lines = Vec::new();
        // Both strings are fixed ASCII fixtures. Count every wrapped line before
        // arming Enter, including after a resize or a change of scope.
        for text in [
            "  Command     $ git status --short",
            "  Rule        Exec(git status)",
        ] {
            for part in text.as_bytes().chunks(width.max(1)) {
                lines.push(row(std::str::from_utf8(part).unwrap(), Tone::Label));
            }
        }
        lines.push(row("", Tone::Plain));
        lines.push(self.scope.line(width, 0));
        lines.push(if self.scope.focused() {
            row("  Deny", Tone::Muted)
        } else {
            row("› Deny", Tone::Accent)
        });
        self.reviewed = height >= lines.len() && width >= self.scope.preferred_width();
        WidgetOutput::new(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_action_and_offer_ids_belong_to_the_request() {
        let mut review = Review::new(Some("once-7"), &SCOPES[..1], "no-7", None);
        assert!(!review.scope.focused());
        assert!(!review.output(60, 8).lines[3].text().contains('→'));
        for key in [
            Key::Right,
            Key::Char('2'),
            Key::Up,
            Key::Char('3'),
            Key::Char('4'),
        ] {
            assert_eq!(review.handle(key), Flow::Stay);
            assert_eq!(review.scope.candidate_id(), Some("once-7"));
        }
        review.handle(Key::Down);
        assert_eq!(review.handle(Key::Enter), Flow::Close(true));
        assert_eq!(review.handle(Key::Enter), Flow::Stay);
        assert_eq!(review.outcome, Some(Ok("no-7".into())));
    }

    #[test]
    fn switching_rows_preserves_scope_and_escape_answers_nothing() {
        let mut review = Review::new(Some("now"), SCOPES, "no", Some(Action::Allow));
        assert!(review.scope.focused());
        assert_eq!(review.scope.candidate_id(), Some("now"));
        for key in [Key::Right, Key::Down, Key::Char('4'), Key::Up] {
            assert_eq!(review.handle(key), Flow::Stay);
            assert_eq!(review.scope.candidate_id(), Some("grant-session"));
        }
        review.handle(Key::Char('4'));
        review.handle(Key::Right);
        assert_eq!(review.scope.candidate_id(), Some("grant-permanent"));
        assert!(review.outcome.is_none());
        assert_eq!(review.handle(Key::Esc), Flow::Close(false));
        assert_eq!(review.handle(Key::Enter), Flow::Stay);
        assert_eq!(review.outcome, Some(Err(Cancelled)));
        assert_eq!(Review::default().scope.candidate_id(), Some("grant-once"));
    }

    #[test]
    fn broader_grants_need_a_choice_and_a_complete_visible_preview() {
        let mut review = Review::new(None, SCOPES, "no", Some(Action::Allow));
        review.output(60, 8);
        assert_eq!(review.handle(Key::Enter), Flow::Stay);
        review.handle(Key::Char('2'));
        assert_eq!(review.handle(Key::Enter), Flow::Stay);
        for (width, height) in [(0, 0), (20, 10), (60, 4)] {
            review.output(width, height);
            assert_eq!(review.handle(Key::Enter), Flow::Stay);
        }
        review.output(60, 8);
        assert_eq!(review.handle(Key::Enter), Flow::Close(true));
        assert_eq!(review.outcome, Some(Ok("grant-project".into())));
    }
}
