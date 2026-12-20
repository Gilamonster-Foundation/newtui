//! The same binding can be mounted more than once without sharing a target.
#[path = "../examples/support/live_layouts.rs"]
mod fixtures;
use fixtures::{bindings, deployment, session};
use newtui::interface::{Address, Bindings, Control, Definition, Node, Policy, Slot, Source};

#[test]
fn two_hosts_change_only_the_definition() {
    for (layout, stream, editor, plan) in [
        (session(), "events", "draft", true),
        (deployment(), "hosts", "filter", false),
    ] {
        let tree = layout.bind(&bindings()).unwrap();
        let root = &tree.definition().root;
        assert_eq!(
            root.child(Slot::Body).unwrap().control.source(),
            Some(stream)
        );
        assert_eq!(
            root.child(Slot::Footer).unwrap().control.source(),
            Some(editor)
        );
        assert_eq!(root.child(Slot::AboveInput).is_some(), plan);
        assert_eq!(tree.node("history").unwrap().id, "history");
    }
}

#[test]
fn locators_survive_reordering_relabelling_and_shared_sources() {
    let list = |id| Node::accordion(id, "events", Policy::default());
    let a = list("left").at(Slot::Body);
    let b = list("right").at(Slot::AboveInput);
    let mut tree = Definition::new(Node::frame("pair", [a.clone(), b.clone()]))
        .bind(&bindings())
        .unwrap();
    let first = tree.node("left").unwrap().address().occurrence("build/3");
    assert_ne!(
        first,
        tree.node("right").unwrap().address().occurrence("build/3")
    );
    assert_ne!(first, Address::node("left/build/3"));
    tree.replace(
        Definition::new(Node::frame("pair", [b, a.label("Other title")])),
        &bindings(),
    )
    .unwrap();
    assert_eq!(
        tree.nodes().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        ["pair", "right", "left"]
    );
    assert_eq!(
        tree.node("left").unwrap().address().occurrence("build/3"),
        first
    );
}

#[test]
fn nested_host_and_standalone_root_require_only_declared_sources() {
    let sources = Bindings::from([("table", Source::Host), ("show", Source::Flag)]);
    let table = Node::host("results", "table").visible_when("show");
    Definition::new(table.clone()).bind(&sources).unwrap();
    let nested = Node::frame("middle", [table.at(Slot::Body)]);
    let d = Definition::new(Node::frame("outer", [nested.at(Slot::Body)]));
    assert!(d.bind(&sources).unwrap().node("results").is_some());
    // A declaration suffices even before the first row arrives.
    Definition::new(Node::accordion("empty", "events", Policy::default()))
        .bind(&bindings())
        .unwrap();
}

#[test]
fn invalid_replacement_is_atomic_and_path_qualified() {
    let mut tree = session().bind(&bindings()).unwrap();
    let before = tree.clone();
    let frame = |children: Vec<Node>| Definition::new(Node::frame("outer", children));
    let editor = || Node::input("prompt", "draft", 2);
    let mut version = session();
    version.version = 2;
    let bad = [
        (version, "version", "unsupported"),
        (
            frame(vec![editor().at(Slot::Footer), editor().at(Slot::Body)]),
            "root.children[1].id",
            "duplicate",
        ),
        (
            frame(vec![
                editor().at(Slot::Footer),
                Node::input("other", "draft", 2).at(Slot::Footer),
            ]),
            "root.children[1].slot",
            "occupied",
        ),
        (frame(vec![editor()]), "root.children[0].slot", "missing"),
        (
            frame(vec![editor().at(Slot::Header)]),
            "root.children[0].slot",
            "header",
        ),
        (
            Definition::new(editor().at(Slot::Footer)),
            "root.slot",
            "root",
        ),
        (
            Definition::new(Node::gated_input("prompt", "draft", 2, "steps")),
            "root.enabled",
            "Flag",
        ),
        (
            Definition::new(editor().visible_when("lost")),
            "root.visible",
            "lost",
        ),
        (
            Definition::new(Node::host("custom", "draft")),
            "root.source",
            "Host",
        ),
        (
            Definition::new(Node::input("", "draft", 1)),
            "root.id",
            "empty",
        ),
        (
            Definition::new(Node::input("e", "draft", 0)),
            "root.max_rows",
            "positive",
        ),
        (
            Definition::new(Node::input("e", "unknown", 1)),
            "root.source",
            "unknown",
        ),
    ];
    for (bad, path, reason) in bad {
        let error = tree.replace(bad, &bindings()).unwrap_err();
        assert_eq!(error.path, path, "{error}");
        assert!(error.to_string().contains(reason), "{error}");
        assert_eq!(tree, before);
    }
    for percent in [0, 101, 255] {
        let mut bad = session();
        let Control::Frame(children) = &mut bad.root.control else {
            unreachable!()
        };
        let Control::Accordion { policy, .. } = &mut children[1].control else {
            unreachable!()
        };
        policy.window_percent = percent;
        let error = tree.replace(bad, &bindings()).unwrap_err();
        assert_eq!(error.path, "root.children[1].window_percent");
        assert_eq!(tree, before);
    }
}
