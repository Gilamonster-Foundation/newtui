//! #83. Dialogs use the normal document and binding boundary.
#![cfg(feature = "layout-documents")]
use content_addressable::ContentAddressable;
use newtui::{
    interface::{
        documents::{read, write, Format},
        runtime::Runtime,
        Bindings, Bound, Source,
    },
    Component,
};

const YAML: &str = include_str!("../demos/layouts/dialog.yaml");

fn bindings() -> Bindings {
    Bindings::from([
        ("status", Source::Status),
        ("work", Source::Entries),
        ("draft", Source::Editor),
        ("prompt", Source::Host),
        ("preview", Source::Host),
    ])
}

fn load(text: &str) -> Bound {
    read(text, Format::Yaml, &bindings()).unwrap()
}

#[test]
fn a_dialog_is_data_in_an_existing_layout() {
    let bound = load(YAML);
    assert_eq!(
        bound
            .node("activity")
            .unwrap()
            .dialog
            .as_ref()
            .unwrap()
            .blocks
            .len(),
        2
    );
    for format in [Format::Json, Format::Yaml] {
        let text = write(&bound, format).unwrap();
        let decoded = read(&text, format, &bindings()).unwrap();
        assert_eq!(bound, decoded);
        assert_eq!(
            bound.definition().content_id().unwrap(),
            decoded.definition().content_id().unwrap()
        );
        assert!(!text.contains("offsets"));
    }
}

#[test]
fn semantics_change_identity_and_reverting_restores_it() {
    let base = load(YAML);
    let id = base.definition().content_id().unwrap();
    let fingerprint = Runtime::new(base.clone(), "input").fingerprint();
    for (from, to) in [
        ("modal: true", "modal: false"),
        ("alignment: center", "alignment: top_left"),
        ("dismissed", "deferred"),
        ("placement: screen", "placement: parent"),
        ("value: apply", "value: defer"),
        ("wrap: false", "wrap: true"),
        ("max_rows: 12", "max_rows: 8"),
        ("unit: percent", "unit: cells"),
    ] {
        let changed = load(&YAML.replace(from, to));
        assert_ne!(changed.definition().content_id().unwrap(), id);
        assert_ne!(
            Runtime::new(changed.clone(), "input").fingerprint(),
            fingerprint
        );
        let mut next = changed;
        next.replace(base.definition().clone(), &bindings())
            .unwrap();
        assert_eq!(next.definition().content_id().unwrap(), id);
        assert_eq!(
            write(&base, Format::Json).unwrap(),
            write(&next, Format::Json).unwrap()
        );
    }
}

#[test]
fn bad_prompts_do_not_replace_the_live_layout() {
    for (from, to, field) in [
        ("modal: true", "modal: true\n        modal: false", "modal"),
        ("modal: true", "modal: null", "modal"),
        ("draggable: true", "draggable: null", "draggable"),
        ("resizable: true", "preset: confirm", "preset"),
        ("value: 86", "value: 101", "width"),
        ("max_columns: 94", "max_columns: 0", "max_columns"),
        ("max_rows: 5", "max_rows: 0", "max_rows"),
        ("source: prompt", "source: missing", "source"),
        ("source: preview", "source: draft", "source"),
        ("value: skip", "value: revise", "value"),
        ("title: Review change", "title: '  '", "title"),
        ("on_close: dismissed", "on_close: ''", "on_close"),
        ("label: Skip", "label: ' '", "label"),
        ("wrap: false", "highlight: true", "highlight"),
    ] {
        let error = read(&YAML.replace(from, to), Format::Yaml, &bindings())
            .unwrap_err()
            .to_string();
        assert!(error.contains(field), "{field} missing from {error}");
    }
    let mut layout = load(YAML);
    let before = layout.clone();
    let mut invalid = layout.definition().clone();
    if let newtui::interface::Control::Frame(children) = &mut invalid.root.control {
        children[1].dialog.as_mut().unwrap().blocks.clear();
    }
    let error = layout.replace(invalid, &bindings()).unwrap_err();
    assert_eq!(error.path, "root.children[1].dialog.blocks");
    assert_eq!(layout, before);
}

/// #83. Existing definitions stay anchored until the caller opts in.
#[test]
fn title_bar_dragging_defaults_off_and_round_trips_as_layout_policy() {
    let implicit = load(&YAML.replace("        draggable: true\n", ""));
    let fixed = load(&YAML.replace("draggable: true", "draggable: false"));
    assert_eq!(implicit, fixed);
    assert!(
        !implicit
            .node("activity")
            .unwrap()
            .dialog
            .as_ref()
            .unwrap()
            .draggable
    );
    let movable = load(YAML);
    assert!(
        movable
            .node("activity")
            .unwrap()
            .dialog
            .as_ref()
            .unwrap()
            .draggable
    );
    assert_ne!(
        movable.definition().content_id().unwrap(),
        fixed.definition().content_id().unwrap()
    );
    assert_ne!(
        Runtime::new(movable, "input").fingerprint(),
        Runtime::new(fixed, "input").fingerprint()
    );
}
