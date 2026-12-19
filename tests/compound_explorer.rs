use newtui::components::compound_picker::{
    Catalogs, CompoundPicker, CompoundResult, CompoundSpec, FieldSpec, Selections,
};
use newtui::components::dialer::DialerSpec;
use newtui::components::picker::{PickerCatalog, PickerChoice, PickerSpec};
use newtui::{properties, Component, Explorer, Fingerprint, Flow, Key, View};

fn menu(id: &str) -> FieldSpec {
    PickerSpec {
        viewport: 1,
        search: Some(1),
        ..PickerSpec::new(id, id, "shared")
    }
    .into()
}

fn form(fields: Vec<FieldSpec>, disabled: u8) -> CompoundPicker {
    let items =
        PickerCatalog::new(
            ["a", "b"]
                .into_iter()
                .enumerate()
                .map(|(i, id)| PickerChoice {
                    disabled: (disabled & (1 << i) != 0).then(|| "blocked".into()),
                    ..PickerChoice::new(id, "AA")
                }),
        )
        .unwrap();
    CompoundPicker::new(
        CompoundSpec::new("root", "Root", fields),
        Catalogs::from([("shared".into(), items)]),
        Selections::from([("x".into(), "a".into()), ("y".into(), "a".into())]),
    )
    .unwrap()
}

// GUARD: identical_labels_retain_hidden_queries_and_choice_ids
#[test]
fn identical_labels_retain_hidden_queries_and_choice_ids() {
    let original = form(vec![menu("x"), menu("y")], 0);
    let mut a = original.clone();
    let mut b = original.clone();
    let mut c = original;
    a.handle(Key::Tab);
    b.handle(Key::Down);
    b.handle(Key::Tab);
    c.handle(Key::Char('a'));
    c.handle(Key::Tab);
    assert_eq!(a.view(), b.view());
    assert_eq!(a.view(), c.view());
    assert_ne!(a.fingerprint(), b.fingerprint());
    assert_ne!(a.fingerprint(), c.fingerprint());
    assert_eq!(b.candidate_id("x"), Some("b"));
    assert_eq!(b.candidate_id("y"), Some("a"));
    b.handle(Key::BackTab);
    assert_eq!(b.picker("x").unwrap().window().top, 1);
    assert_eq!(b.picker("y").unwrap().window().top, 0);
    c.handle(Key::Char('z'));
    c.handle(Key::BackTab);
    assert_eq!(c.picker("x").unwrap().filter(), "a");
    assert_eq!(c.picker("y").unwrap().filter(), "z");
    assert_eq!(c.handle(Key::Enter), Flow::Stay);
}

// Check the actual typed decision on every edge, including terminal edges
// where an observation of the displayed labels cannot distinguish the IDs.
struct Checked {
    form: CompoundPicker,
    disabled: u8,
}

impl Component for Checked {
    fn view(&self) -> View {
        self.form.view()
    }
    fn fingerprint(&self) -> Fingerprint {
        self.form.fingerprint()
    }
    fn handle(&mut self, key: Key) -> Flow {
        let f = &mut self.form;
        let flow = f.handle(key);
        match (flow, f.result()) {
            (Flow::Close(true), Some(CompoundResult::Accepted(ids))) => {
                assert_eq!(key, Key::Enter);
                let first = &ids["x"];
                assert_eq!(ids.contains_key("y"), first == "b");
                assert_eq!(ids.len(), 1 + usize::from(first == "b"));
                for id in ids.values() {
                    let mask = match id.as_str() {
                        "a" => 1,
                        "b" => 2,
                        _ => panic!("unknown choice"),
                    };
                    assert_eq!(self.disabled & mask, 0);
                }
            }
            (Flow::Close(false), Some(CompoundResult::Cancelled)) => assert_eq!(key, Key::Esc),
            (Flow::Stay, None) => {}
            other => panic!("inconsistent decision {other:?}"),
        }
        flow
    }
}

// GUARD: bounded_compound_forms_exhaust_their_graphs
#[test]
fn bounded_compound_forms_exhaust_their_graphs() {
    let mut keys = Key::navigation();
    keys.extend([
        Key::Tab,
        Key::BackTab,
        Key::Char('a'),
        Key::Char('z'),
        Key::Backspace,
        Key::Char('2'),
        Key::Other,
    ]);
    for disabled in 0..4 {
        for nested in [false, true] {
            let report = Explorer::new(keys.clone()).explore(
                || {
                    let y = if nested {
                        CompoundSpec::new("group", "Group", vec![menu("y")]).into()
                    } else {
                        FieldSpec::from(DialerSpec {
                            digits: true,
                            ..DialerSpec::new("y", "Y", "shared")
                        })
                    };
                    Checked {
                        form: form(vec![menu("x"), y.enabled_when("x", "b")], disabled),
                        disabled,
                    }
                },
                &[
                    &properties::escape_always_leaves_something(),
                    &properties::selection_is_always_in_range(),
                ],
            );
            assert!(report.exhausted && report.is_clean(), "{report}");
        }
    }
}

#[test]
fn no_active_leaf_has_an_exit_and_no_phantom_cursor() {
    let empty = || {
        CompoundPicker::new(
            CompoundSpec::new("root", "Root", vec![]),
            Catalogs::new(),
            Selections::new(),
        )
        .unwrap()
    };
    assert!(empty().view().rows.is_empty());
    assert!(empty().view().footer.contains("No active fields"));
    let report = Explorer::new([Key::Tab, Key::Other, Key::Enter, Key::Esc]).explore(
        empty,
        &[&properties::escape_always_closes_without_applying()],
    );
    assert!(report.exhausted && report.is_clean(), "{report}");
}
