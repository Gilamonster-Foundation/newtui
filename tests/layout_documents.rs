//! Test the optional adapter at its public boundary.
#![cfg(feature = "layout-documents")]
#[path = "../examples/support/live_layouts.rs"]
mod layouts;
use content_addressable::ContentAddressable;
use newtui::interface::{
    documents::{read, write, Error, Format},
    Bindings, Bound, Definition, Node, Pin, Policy, Role, Slot, Source,
};

const SESSION: &str = include_str!("../demos/layouts/session.yaml");
const JSON: &str = include_str!("../demos/layouts/session.json");

#[test]
fn documents_and_rust_have_one_normalized_content_identity() {
    for (definition, json, yaml) in [
        (layouts::session(), JSON, SESSION),
        (
            layouts::deployment(),
            include_str!("../demos/layouts/deployment.json"),
            include_str!("../demos/layouts/deployment.yaml"),
        ),
    ] {
        let bound = definition.bind(&layouts::bindings()).unwrap();
        for (text, format) in [(json, Format::Json), (yaml, Format::Yaml)] {
            let parsed = read(text, format, &layouts::bindings()).unwrap();
            assert_eq!(bound, parsed);
            assert_eq!(
                bound.definition().content_id().unwrap(),
                parsed.definition().content_id().unwrap()
            );
            let exported = write(&parsed, format).unwrap();
            assert_eq!(
                read(&exported, format, &layouts::bindings()).unwrap(),
                bound
            );
            assert!(!exported.contains("cursor"));
        }
    }
}

fn yaml(source: &str) -> Result<Bound, Error> {
    read(source, Format::Yaml, &layouts::bindings())
}

#[test]
fn structural_errors_have_paths_and_leave_the_host_layout_in_place() {
    for (text, field) in [
        (SESSION.replace("version: 1", "version: 7"), "version"),
        (
            SESSION.replace("id: plan", "id: history"),
            "root.children[2].id",
        ),
        (
            SESSION.replace("slot: above_input", "slot: body"),
            "root.children[2].slot",
        ),
        (
            SESSION.replace("40", "0"),
            "root.children[1].window_percent",
        ),
        (
            SESSION.replace("40", "101"),
            "root.children[1].window_percent",
        ),
        (
            SESSION.replace("source: draft", "source: events"),
            "root.children[3].source",
        ),
        (
            SESSION.replace("enabled: ready", "enabled: unavailable"),
            "root.children[3].enabled",
        ),
        (
            SESSION.replace("source: events", "source: unknown"),
            "root.children[1].source",
        ),
        (
            SESSION.replace("kind: status", "kind: host"),
            "root.children[0].pin",
        ),
        (
            SESSION.replace("kind: status, source: status, ", "kind: status, "),
            "root.children[0].source",
        ),
    ] {
        let Error::Invalid(err) = yaml(&text).unwrap_err() else {
            panic!("{text}")
        };
        assert_eq!(err.path, field);
        assert!(!err.reason.is_empty());
    }
}

#[test]
fn syntax_and_duplicate_keys_are_located_before_binding() {
    for (text, format) in [
        (
            SESSION.replace("preview_rows: 3", "preview_rows: 3\n      preview_rows: 2"),
            Format::Yaml,
        ),
        (
            SESSION.replace("kind: accordion", "kind: command"),
            Format::Yaml,
        ),
        (
            SESSION.replace("role: input", "role: executable"),
            Format::Yaml,
        ),
        (
            JSON.replace(
                "\"preview_rows\": 3",
                "\"preview_rows\": 3, \"preview_rows\": 0",
            ),
            Format::Json,
        ),
        (
            JSON.replace(
                "\"kind\": \"input\"",
                "\"kind\": \"input\", \"command\": \"ignored\"",
            ),
            Format::Json,
        ),
        (JSON.replace("\"status\",", "\"status\", !"), Format::Json),
    ] {
        let err = read(&text, format, &layouts::bindings()).unwrap_err();
        let Error::Syntax { path, location, .. } = &err else {
            panic!("{err}")
        };
        assert!(path.contains("root.children"), "{err}");
        assert!(location.is_some_and(|(l, c)| l > 0 && c > 0), "{err}");
    }
    assert!(yaml(&format!("{SESSION}\n---\n{SESSION}")).is_err());
    assert!(read(&format!("{JSON} true"), Format::Json, &layouts::bindings()).is_err());
}

#[test]
fn defaults_preserve_source_order_roles_and_literal_labels() {
    let host = Bindings::from([
        ("t", Source::Host),
        ("s", Source::Status),
        ("e", Source::Entries),
    ]);
    let layout = Definition::new(Node::frame(
        "root",
        [
            Node::host("table", "t")
                .at(Slot::Footer)
                .label("$(example)")
                .style(Role::Muted),
            Node::accordion("items", "e", Policy::default()).at(Slot::Body),
            Node::status("title", "s", Pin::OnReach).at(Slot::Header),
        ],
    ));
    let text = "version: 1
root:
  kind: frame
  id: root
  children:
    - {id: table, kind: host, slot: footer, source: t, label: '$(example)', role: muted}
    - {id: items, kind: accordion, slot: body, source: e}
    - {id: title, kind: status, slot: header, source: s}";
    assert_eq!(
        read(text, Format::Yaml, &host).unwrap().definition(),
        &layout
    );
}
