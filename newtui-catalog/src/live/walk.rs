//! Exhaust the small, filtered host fixture with no clock or text mutations.
use super::*;
use newtui::{properties, Component, Explorer, Fingerprint, Flow, View};

struct Host(Scene);

impl Component for Host {
    fn handle(&mut self, key: Key) -> Flow {
        let s = &mut self.0;
        let before = snapshot(&s.editor);
        let was_child = s.history().focused_child().is_some();
        let prior = s.history().reading("ams").unwrap();
        let visible = s.history().window("ams").unwrap();
        let cursor = s.result();
        // The alphabet exercises navigation only. "i" is a table gesture
        // exclusively at a header. Text editing has its own unbounded tests.
        if key != Key::Char('i') || s.focus() == Focus::History {
            s.key(key);
        }
        assert_eq!(s.editor.text(), "ams");
        if was_child {
            assert_eq!(before, snapshot(&s.editor));
            assert_eq!(s.history().focused_child().is_none(), key == Key::Esc);
            assert_eq!(s.focus(), Focus::History);
            let after = s.history().reading("ams").unwrap();
            // Only the child can move the cursor. If it crosses either
            // edge, scroll just far enough without toggling the parent.
            let row = match key {
                Key::Down => (cursor + 1).min(story::RESULTS.len() - 1),
                Key::Up => cursor.saturating_sub(1),
                Key::End => story::RESULTS.len() - 1,
                _ => cursor,
            };
            assert_eq!(s.result(), row);
            let offset = prior
                .offset
                .clamp(row.saturating_sub(visible.len() - 1), row);
            assert_eq!(
                after,
                newtui::components::accordion::Reading { offset, ..prior }
            );
        }
        let frame = s.frame();
        assert_eq!(
            frame.body + frame.editor + frame.help + frame.banner,
            s.size.1
        );
        assert!(s.result() < story::RESULTS.len());
        let window = s.part(&s.entries[0], &frame);
        assert!(window.height() <= frame.body);
        assert!(window.range.end <= story::RESULTS.len());
        if s.history().focused_child().is_some() {
            assert_eq!(s.history().selected_id(), Some("ams"));
            assert!(window.range.contains(&s.result()));
        }
        let manual = s.history().reading("ams").unwrap().manual;
        s.refresh();
        assert_eq!(manual, s.history().reading("ams").unwrap().manual);
        Flow::Stay
    }

    fn view(&self) -> View {
        self.0.history().view()
    }

    fn fingerprint(&self) -> Fingerprint {
        let s = &self.0;
        s.ui.fingerprint()
            .and(s.focus() as u8)
            .and(s.editor.cursor_byte())
            .and(s.result())
            .and(s.show_top)
    }
}

#[test]
fn nested_focus_and_manual_folds_exhaust_the_filtered_host() {
    use Key::*;
    let keys = [
        Tab,
        BackTab,
        Left,
        Right,
        Up,
        Down,
        Enter,
        Esc,
        Char('i'),
        End,
    ];
    let report = Explorer::new(keys).max_states(1024).max_depth(32).explore(
        || {
            let mut s = Scene::new(Definition::deployment());
            s.size = (44, 12);
            s.editor.insert("ams");
            s.refresh();
            Host(s)
        },
        &[&properties::selection_is_always_in_range()],
    );
    assert!(report.is_clean() && report.exhausted, "{report}");
    eprintln!(
        "{} states, {} transitions, exhausted: {}",
        report.states, report.transitions, report.exhausted
    );
}

/// #69. Freeze the stream at the overflow threshold. Exercise both routes
/// without mixing the unbounded clock or an arbitrary draft into the graph.
struct Launch(Scene);

impl Component for Launch {
    fn handle(&mut self, key: Key) -> Flow {
        let s = &mut self.0;
        let draft = snapshot(&s.editor);
        s.key(key);
        let manual = s.history().reading("startup").unwrap().manual;
        s.refresh();
        assert_eq!(s.history().selected_id(), Some("startup"));
        assert_eq!(s.history().reading("startup").unwrap().manual, manual);
        assert_eq!(draft, snapshot(&s.editor));
        assert!(!s.ui.region("prompt").unwrap().enabled);
        let frame = s.frame();
        assert_eq!(
            frame.banner + frame.body + frame.editor + frame.help,
            s.size.1
        );
        let window = s.part(&s.entries[0], &frame);
        assert!(window.height() <= frame.body && window.range.len() <= frame.cap);
        assert!(window.range.end <= window.rows.len());
        if let Some(choice) = manual {
            assert_eq!(window.open, choice);
        }
        Flow::Stay
    }

    fn view(&self) -> View {
        self.0.history().view()
    }

    fn fingerprint(&self) -> Fingerprint {
        let s = &self.0;
        s.ui.fingerprint()
            .and(s.show_top)
            .and(s.source_anchor("startup"))
    }
}

#[test]
fn disabled_editor_and_overflow_exhaust_both_banner_policies() {
    use Key::*;
    let keys = [Tab, BackTab, Left, Right, Up, Down, Enter, Esc, End];
    for pin in [Pin::OnReach, Pin::Scroll] {
        let report = Explorer::new(keys).max_states(1024).max_depth(40).explore(
            || {
                let mut def = Definition::session();
                def.tune(Slot::Header, |control| {
                    if let Control::Status { pin: value, .. } = control {
                        *value = pin;
                    }
                });
                let mut s = Scene::new(def);
                s.size = (36, 12);
                s.tick = 5;
                s.refresh();
                Launch(s)
            },
            &[&properties::selection_is_always_in_range()],
        );
        assert!(report.is_clean() && report.exhausted, "{pin:?} {report}");
        eprintln!(
            "{pin:?} {} states, {} transitions, exhausted: {}",
            report.states, report.transitions, report.exhausted
        );
    }
}
