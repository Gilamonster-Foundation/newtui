//! Exhaust the small, filtered host fixture with no clock or text mutations.
use super::*;
use newtui::{properties, Component, Explorer, Fingerprint, Flow, View};

struct Host(Scene);

impl Component for Host {
    fn handle(&mut self, key: Key) -> Flow {
        let s = &mut self.0;
        let before = s.editor.clone();
        let was_child = s.history.focused_child().is_some();
        let prior = s.history.reading("ams").unwrap();
        // The alphabet exercises navigation only. "i" is a table gesture
        // exclusively at a header. Text editing has its own unbounded tests.
        if key != Key::Char('i') || s.focus == Focus::History {
            s.key(key);
        }
        assert_eq!(s.editor.text, "ams");
        if was_child {
            assert_eq!(before, s.editor);
            assert_eq!(s.history.focused_child().is_none(), key == Key::Esc);
            assert_eq!(s.focus, Focus::History);
            assert_eq!(prior, s.history.reading("ams").unwrap());
        }
        let frame = s.frame();
        assert_eq!(
            frame.body + frame.editor + frame.help + frame.banner,
            s.size.1
        );
        assert!(s.result < story::RESULTS.len());
        let window = s.part(&s.entries[0], &frame);
        assert!(window.height() <= frame.body);
        assert!(window.range.end <= story::RESULTS.len());
        if s.history.focused_child().is_some() {
            assert_eq!(s.history.selected_id(), Some("ams"));
            assert!(window.range.contains(&s.result));
        }
        let manual = s.history.reading("ams").unwrap().manual;
        s.refresh();
        assert_eq!(manual, s.history.reading("ams").unwrap().manual);
        Flow::Stay
    }

    fn view(&self) -> View {
        self.0.history.view()
    }

    fn fingerprint(&self) -> Fingerprint {
        let s = &self.0;
        s.history
            .fingerprint()
            .and(s.focus as u8)
            .and(s.editor.cursor)
            .and(s.result)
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
