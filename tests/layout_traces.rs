//! Compare behavior without requiring a renderer, file I/O or an event loop.
#![cfg(feature = "layout-documents")]
#[path = "../examples/support/live_layouts.rs"]
mod layouts;
use newtui::{
    components::accordion::Item,
    interface::{
        documents::{read, Format},
        runtime::{Effect, Entry, Extent, Inputs, Intent, Runtime, Snapshot},
        Bound,
    },
    layout::{frame::Anchor, Rect},
    Component, Key,
};

const SESSION: &str = include_str!("../demos/layouts/session.yaml");

fn data() -> Inputs {
    let mut values = Inputs::default();
    values
        .metrics
        .sizes
        .insert("status".into(), Extent::rows(4));
    values.metrics.flags.insert("ready".into(), true);
    values
        .metrics
        .anchors
        .insert("session".into(), Anchor::Body(0));
    values.entries.insert(
        "events".into(),
        vec![
            Entry::Authored(Item::new("question", "Human", "").detail("q", 8)),
            Entry::Activity(
                Item::new("startup", "Starting", "")
                    .active(true)
                    .detail("log", 100),
            ),
        ],
    );
    values.entries.insert(
        "hosts".into(),
        vec![Entry::Activity(
            Item::new("host", "Deploy", "failed").child("results", 8),
        )],
    );
    values
}
fn area() -> Rect {
    Rect {
        x: 1,
        y: 2,
        width: 56,
        height: 22,
    }
}

fn replay(bound: Bound, editor: &str) -> Vec<(Intent, Snapshot)> {
    let mut ui = Runtime::new(bound, editor);
    let inputs = data();
    ui.refresh(&inputs, area()).unwrap();
    let mut steps = vec![];
    for key in [
        Key::Char('a'),
        Key::Enter,
        Key::Right,
        Key::Char('i'),
        Key::Down,
        Key::Esc,
        Key::Esc,
    ] {
        if key == Key::Right {
            ui.enter("history");
        }
        if key == Key::Down {
            ui.resize(Rect {
                height: 12,
                ..area()
            });
        }
        steps.push((ui.dispatch(key), ui.snapshot()));
    }
    assert_eq!(steps[0].0.effect, Effect::Edit(Key::Char('a')));
    assert_eq!(steps[1].0.effect, Effect::Submit);
    assert_ne!(steps[2].0.effect, Effect::Submit);
    steps
}

#[test]
fn typed_regions_focus_and_effects_agree_across_all_three_inputs() {
    for (layout, json, yaml, editor) in [
        (
            layouts::session(),
            include_str!("../demos/layouts/session.json"),
            SESSION,
            "prompt",
        ),
        (
            layouts::deployment(),
            include_str!("../demos/layouts/deployment.json"),
            include_str!("../demos/layouts/deployment.yaml"),
            "query",
        ),
    ] {
        let bindings = layouts::bindings();
        let rust = replay(layout.bind(&bindings).unwrap(), editor);
        for (text, format) in [(json, Format::Json), (yaml, Format::Yaml)] {
            assert_eq!(rust, replay(read(text, format, &bindings).unwrap(), editor));
        }
    }
}

#[test]
fn valid_edits_recompose_and_bad_edits_preserve_the_open_reader_and_draft() {
    let load = |s: &str| read(s, Format::Yaml, &layouts::bindings());
    let values = data();
    let mut ui = Runtime::new(load(SESSION).unwrap(), "prompt");
    ui.refresh(&values, area()).unwrap();
    assert_eq!(ui.region("banner").unwrap().region.area.height, 1);
    let history = ui.list("history").unwrap();
    assert_eq!(history.window("startup"), Some(93..100));
    assert_eq!(history.window("question"), Some(0..3));
    let edited = SESSION
        .replace("on_reach", "scroll")
        .replace("40", "60")
        .replace("preview_rows: 3", "preview_rows: 1");
    ui.reconcile(load(&edited).unwrap(), &values, area())
        .unwrap();
    assert_eq!(ui.region("banner").unwrap().region.area.height, 0);
    let history = ui.list("history").unwrap();
    assert_eq!(history.window("startup"), Some(89..100));
    assert_eq!(history.window("question"), Some(0..1));
    let mut draft = String::new();
    if let Effect::Edit(Key::Char(c)) = ui.dispatch(Key::Char('x')).effect {
        draft.push(c);
    }
    ui.enter("history");
    ui.dispatch(Key::PageUp);
    let previous = ui.fingerprint();
    let apply = |ui: &mut Runtime, source: &str| {
        let next = load(source).map_err(|e| e.to_string())?;
        ui.reconcile(next, &values, area())
            .map_err(|e| e.to_string())
    };
    assert!(apply(&mut ui, &edited.replace("ready", "offline")).is_err());
    assert_eq!(previous, ui.fingerprint());
    assert_eq!(draft, "x");
    assert_eq!(ui.dispatch(Key::Esc).effect, Effect::Returned);
    assert_eq!(ui.focused(), Some("prompt"));
}
