use newtui::components::doc_tabs::{DocTabs, Event, ExternalChange, Mode};
use newtui::{properties, Component, Explorer, Fingerprint, Flow, Key, View};

fn opened(count: usize, mask: usize) -> DocTabs {
    let mut tabs = DocTabs::default();
    for (i, id) in ["a", "b", "c"].into_iter().take(count).enumerate() {
        tabs.open(id, "same");
        tabs.set_dirty(id, mask & (1 << i) != 0);
    }
    tabs.take_events();
    tabs
}

// Exercise typed effects even on edges to an already visited state.
struct Checked(DocTabs);

impl Component for Checked {
    fn view(&self) -> View {
        self.0.view()
    }
    fn fingerprint(&self) -> Fingerprint {
        self.0.fingerprint()
    }

    fn handle(&mut self, key: Key) -> Flow {
        let tabs = &mut self.0;
        let before = tabs.clone();
        let flow = tabs.handle(key);
        let events = tabs.take_events();
        let Some(active) = before.active() else {
            assert!(tabs.active().is_none() && events.is_empty() && tabs.tabs().is_empty());
            return flow;
        };
        let id = active.id.clone();
        let pending = before.confirming();
        let index = before.view().selected().unwrap();
        let mut expected = before.tabs().to_vec();
        let mut focus = index;
        let mut confirm = false;
        let mut effects = vec![];
        match (pending, key) {
            (true, Key::Enter) | (false, Key::Ctrl('w')) if pending || !active.dirty => {
                assert_eq!(active.dirty, pending);
                expected.remove(index);
                focus = index.min(expected.len().saturating_sub(1));
                effects.push(Event::Closed {
                    id,
                    discarded: pending,
                });
                if let Some(next) = expected.get(focus) {
                    effects.push(Event::Activated(next.id.clone()));
                }
            }
            (true, _) => effects.push(Event::ConfirmDeclined(id)),
            (false, Key::Ctrl('w')) => {
                assert!(active.dirty);
                effects.push(Event::CloseRequested(id));
                confirm = true;
            }
            (false, Key::Ctrl('e')) => {
                let mode = if active.mode == Mode::View {
                    Mode::Edit
                } else {
                    Mode::View
                };
                expected[index].mode = mode;
                effects.push(Event::ModeChanged { id, mode });
                let mut twice = tabs.clone();
                twice.handle(key);
                assert_eq!(before.fingerprint(), twice.fingerprint());
            }
            (false, Key::Tab | Key::BackTab) if expected.len() > 1 => {
                let delta = if key == Key::Tab {
                    1
                } else {
                    expected.len() - 1
                };
                focus = (index + delta) % expected.len();
                effects.push(Event::Activated(expected[focus].id.clone()));
            }
            _ => {}
        }
        assert_eq!(
            flow,
            if !pending && key == Key::Esc {
                Flow::Close(false)
            } else {
                Flow::Stay
            }
        );
        assert_eq!(tabs.confirming(), confirm);
        assert_eq!(tabs.tabs(), expected);
        assert_eq!(tabs.active(), expected.get(focus));
        assert_eq!(events, effects);
        for tab in &expected {
            let mut changed = tabs.clone();
            let result = changed.external_change(&tab.id);
            assert_eq!(
                result,
                Some(if tab.dirty {
                    ExternalChange::Conflict
                } else {
                    ExternalChange::Reload
                })
            );
            let mut want = expected.clone();
            want.iter_mut().find(|t| t.id == tab.id).unwrap().stale = tab.dirty;
            assert_eq!(changed.tabs(), want);
        }
        flow
    }
}

// GUARD: every_document_transition_protects_unsaved_work
#[test]
fn every_document_transition_protects_unsaved_work() {
    for n in 0..=3 {
        for mask in 0..1 << n {
            let report = Explorer::new([
                Key::Tab,
                Key::BackTab,
                Key::Ctrl('e'),
                Key::Ctrl('w'),
                Key::Enter,
                Key::Other,
                Key::Esc,
                Key::Char('y'),
            ])
            .explore(
                || Checked(opened(n, mask)),
                &[&properties::escape_always_leaves_something()],
            );
            assert!(report.exhausted && report.is_clean(), "{report}");
        }
    }
}

#[test]
fn identity_and_host_updates_cannot_retarget_confirmation() {
    let mut t = opened(2, 3);
    let mut other = DocTabs::default();
    other.open("b", "same");
    other.open("a", "same");
    other.set_dirty("a", true);
    other.set_dirty("b", true);
    assert_eq!(t.view(), other.view());
    assert_ne!(t.fingerprint(), other.fingerprint());
    let base = t.fingerprint();
    t.mark_stale("a");
    assert_ne!(base, t.fingerprint());
    t.clear_stale("a");
    assert_eq!(base, t.fingerprint());
    assert_eq!(t.external_change("missing"), None);
    t.handle(Key::Ctrl('w'));
    assert_ne!(base, t.fingerprint());
    t.open("a", "ignored");
    t.handle(Key::Enter);
    assert_eq!(t.tabs().len(), 2);
    assert_eq!(t.active().unwrap().id, "a");
    assert_eq!(
        t.take_events(),
        [
            Event::CloseRequested("b".into()),
            Event::ConfirmDeclined("b".into()),
            Event::Activated("a".into())
        ]
    );
    t.handle(Key::Ctrl('w'));
    t.set_dirty("a", false);
    assert!(!t.confirming());
    t.mark_stale("a");
    assert_eq!(t.external_change("a"), Some(ExternalChange::Reload));
    assert!(!t.active().unwrap().stale);
}
