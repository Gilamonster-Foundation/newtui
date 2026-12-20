//! Exhaust small compositions independently of the long catalog replay.
use newtui::{
    components::accordion::Item,
    interface::{
        runtime::{Effect, Entry, Inputs, Runtime},
        Bindings, Definition, Node, Policy, Slot, Source,
    },
    layout::Rect,
    properties, Component, Explorer, Fingerprint, Flow, Key, View,
};

const SCREEN: Rect = Rect {
    x: 2,
    y: 3,
    width: 20,
    height: 7,
};

fn fixture(twin: bool) -> Walk {
    let mut children = vec![
        Node::input("editor", "draft", 1).at(Slot::Footer),
        Node::accordion("body", "jobs", Policy::default()).at(Slot::Body),
    ];
    if twin {
        children.push(Node::accordion("other", "jobs", Policy::default()).at(Slot::AboveInput));
    }
    let root = Node::frame("screen", children);
    let bindings = Bindings::from([("jobs", Source::Entries), ("draft", Source::Editor)]);
    let mut runtime = Runtime::new(Definition::new(root).bind(&bindings).unwrap(), "editor");
    let mut inputs = Inputs::default();
    let entry = Item::new("one", "Build", "").active(true);
    inputs.entries.insert(
        "jobs".into(),
        vec![Entry::Activity(if twin {
            entry.detail("rows", 1)
        } else {
            entry.child("rows", 2)
        })],
    );
    runtime.refresh(&inputs, SCREEN).unwrap();
    Walk(runtime)
}

struct Walk(Runtime);

impl Component for Walk {
    fn view(&self) -> View {
        self.0.view()
    }
    fn fingerprint(&self) -> Fingerprint {
        self.0.fingerprint()
    }
    fn handle(&mut self, key: Key) -> Flow {
        let app = &mut self.0;
        let before = app.snapshot();
        let mut flow = Flow::Stay;
        let old = app.focused().unwrap().to_owned();
        match key {
            Key::Ctrl('b') => {
                app.enter("body");
            }
            Key::Ctrl('o') => {
                app.enter("other");
            }
            _ => {
                let event = app.dispatch(key);
                let target = event.target.unwrap();
                assert_eq!(old, target.node);
                match event.effect {
                    Effect::Edit(_) | Effect::Submit => assert_eq!(old, "editor"),
                    Effect::Child(Key::Down | Key::Up) => {
                        assert_eq!(Some(&target), before.focus.last());
                        assert!(app.remember(&target, usize::from(key == Key::Down)));
                    }
                    Effect::Child(_) => assert_eq!(Some(&target), before.focus.last()),
                    Effect::List(_) => assert!(target.occurrence.is_some()),
                    Effect::Leave => flow = Flow::Close(false),
                    _ => {}
                }
            }
        }
        let after = app.snapshot();
        assert_eq!(after.focus[0].node, "screen");
        assert!(after.regions.iter().any(|p| p.address == after.focus[1]));
        let mut taken = std::collections::BTreeSet::new();
        for p in after.regions {
            let a = p.region.area;
            assert_eq!((a.x, a.width), (SCREEN.x, SCREEN.width));
            assert!(a.y >= SCREEN.y && a.y + a.height <= SCREEN.y + SCREEN.height);
            assert!(p.region.rows.len() <= usize::from(a.height));
            assert!((a.y..a.y + a.height).all(|line| taken.insert(line)));
            if p.address.node != old {
                assert_eq!(
                    before.rows.get(&p.address.node),
                    after.rows.get(&p.address.node)
                );
            }
        }
        flow
    }
}

#[test]
fn finite_compositions_exhaust_without_cross_routing() {
    for twin in [true, false] {
        let mut keys = vec![Key::Ctrl('b'), Key::Esc, Key::Enter, Key::Right, Key::End];
        if twin {
            keys.push(Key::Ctrl('o'));
        } else {
            keys.extend([Key::Char('i'), Key::Down, Key::Up]);
        }
        let report = Explorer::new(keys).explore(
            || fixture(twin),
            &[&properties::selection_is_always_in_range()],
        );
        eprintln!(
            "two lists={twin}: {} states, {} transitions",
            report.states, report.transitions
        );
        let expected = if twin { (125, 750) } else { (66, 528) };
        assert_eq!((report.states, report.transitions), expected);
        assert!(report.exhausted && report.is_clean(), "{report}");
    }
}
