//! Integration tests drive the same public boundary as a terminal host.
use newtui::{
    components::accordion::{Action, Item},
    interface::{
        runtime::{Capability, Effect, Entry, Extent, Inputs, Notice, Runtime},
        Address, Bindings, Bound, Definition, Node, Pin, Policy, Slot, Source,
    },
    layout::Rect,
    Component, Key,
};

fn layout(reversed: bool) -> Bound {
    let bindings = Bindings::from([
        ("jobs", Source::Entries),
        ("draft", Source::Editor),
        ("ready", Source::Flag),
        ("extra", Source::Flag),
        ("status", Source::Status),
    ]);
    let mut nodes = [
        Node::status("banner", "status", Pin::OnReach).at(Slot::Header),
        Node::accordion("history", "jobs", Policy::default()).at(Slot::Body),
        Node::accordion("plan", "jobs", Policy::default())
            .visible_when("extra")
            .at(Slot::AboveInput),
        Node::gated_input("editor", "draft", 3, "ready").at(Slot::Footer),
    ];
    if reversed {
        nodes.reverse();
    }
    Definition::new(Node::frame("session", nodes))
        .bind(&bindings)
        .unwrap()
}

fn inputs(ready: bool) -> Inputs {
    let mut host = Inputs::default();
    host.metrics.flags.insert("ready".into(), ready);
    host.metrics.sizes.insert("status".into(), Extent::rows(2));
    host.metrics
        .sizes
        .insert("draft".into(), Extent { rows: 6, cursor: 4 });
    host.metrics.sizes.insert("jobs".into(), Extent::rows(4));
    host.entries.insert(
        "jobs".into(),
        vec![
            Entry::Activity(Item::new("a", "Fail", "1").child("output", 20)),
            Entry::Activity(Item::new("b", "Pass", "0").detail("output", 7)),
        ],
    );
    host
}
fn area(h: u16) -> Rect {
    Rect {
        x: 3,
        y: 1,
        width: 50,
        height: h,
    }
}
fn app(host: &Inputs) -> Runtime {
    let mut runtime = Runtime::new(layout(false), "editor");
    runtime.refresh(host, area(20)).unwrap();
    runtime
}

#[test]
fn disabled_input_and_child_enter_cannot_edit_or_submit() {
    let mut host = inputs(false);
    let mut ui = app(&host);
    let mut draft = ("double check".to_string(), 6);
    let mut route = |ui: &mut Runtime, key| {
        let response = ui.dispatch(key);
        match response.effect {
            Effect::Edit(Key::Char(c)) => {
                draft.0.insert(draft.1, c);
                draft.1 += c.len_utf8();
            }
            Effect::Edit(Key::Backspace) => {
                draft.1 -= 1;
                draft.0.remove(draft.1);
            }
            Effect::Submit => draft = (String::new(), 0),
            _ => {}
        }
        response
    };
    for key in [Key::Enter, Key::Char('a'), Key::Backspace] {
        assert_eq!(route(&mut ui, key).effect, Effect::Blocked);
    }
    assert_eq!(
        ui.snapshot().notices,
        [Notice::Disabled(Address::node("editor"))]
    );
    assert!(!ui.snapshot().actions.contains(&Capability::Submit));
    assert!(ui.enter("history"));
    route(&mut ui, Key::BackTab);
    assert!(matches!(
        route(&mut ui, Key::Enter).effect,
        Effect::List(Action::Expansion { open: true, .. })
    ));
    route(&mut ui, Key::Char('i'));
    let table = Address::node("history").occurrence("a");
    assert_eq!(
        ui.snapshot().focus,
        [
            Address::node("session"),
            Address::node("history"),
            table.clone()
        ]
    );
    host.metrics.flags.insert("ready".into(), true);
    ui.refresh(&host, area(18)).unwrap();
    assert_eq!(route(&mut ui, Key::Enter).effect, Effect::Child(Key::Enter));
    let down = route(&mut ui, Key::Down);
    assert_eq!(down.target, Some(table.clone()));
    assert_eq!(down.effect, Effect::Child(Key::Down));
    assert!(ui.remember(&table, 9));
    assert_eq!(route(&mut ui, Key::Esc).effect, Effect::Returned);
    assert_eq!(ui.focused(), Some("history"));
    assert_eq!(route(&mut ui, Key::Esc).effect, Effect::Returned);
    assert_eq!(ui.focused(), Some("editor"));
    assert_eq!(draft, ("double check".into(), 6));
    assert_eq!(ui.dispatch(Key::End).effect, Effect::Edit(Key::End));
    assert_eq!(ui.dispatch(Key::Enter).effect, Effect::Submit);
    assert_eq!(ui.region("editor").unwrap().region.rows, 2..5);
    assert_eq!(ui.child_row(&table), Some(9));
}

#[test]
fn shared_sources_reorder_and_hide_without_transferring_state() {
    let mut host = inputs(true);
    host.metrics.flags.insert("extra".into(), true);
    let mut ui = app(&host);
    assert!(ui.enter("history"));
    ui.dispatch(Key::BackTab);
    ui.dispatch(Key::Right);
    ui.dispatch(Key::Down);
    ui.dispatch(Key::Char('i'));
    let target = Address::node("history").occurrence("a");
    ui.remember(&target, 6);
    ui.reconcile(layout(true), &host, area(20)).unwrap();
    assert_eq!(ui.child_row(&target), Some(6));
    assert_eq!(ui.list("history").unwrap().focused_child(), Some("a"));
    assert_eq!(ui.list("plan").unwrap().window("a"), Some(0..0));
    ui.dispatch(Key::Esc);
    assert!(ui.visit("plan"));
    ui.dispatch(Key::Right);
    host.metrics.flags.insert("extra".into(), false);
    ui.refresh(&host, area(20)).unwrap();
    assert_eq!(ui.focused(), Some("editor"));
    assert!(!ui.enter("plan"));
    assert!(ui.enter("history"));
    assert_eq!(ui.list("history").unwrap().reading("a").unwrap().offset, 1);
    ui.dispatch(Key::Char('i'));
    host.entries.get_mut("jobs").unwrap().remove(0);
    ui.refresh(&host, area(20)).unwrap();
    assert_eq!(ui.child_row(&target), None);
    assert_eq!(
        ui.snapshot().focus,
        [Address::node("session"), Address::node("history")]
    );
    host.metrics.flags.insert("extra".into(), true);
    ui.refresh(&host, area(18)).unwrap();
    assert_eq!(
        ui.list("plan").unwrap().reading("b").unwrap().manual,
        Some(true)
    );
    assert_eq!(
        ui.list("history").unwrap().reading("b").unwrap().manual,
        None
    );
    assert_eq!(ui.focused(), Some("history"));
}

#[test]
fn current_hit_plan_tracks_reflow_and_matches_the_keyboard() {
    let mut host = inputs(true);
    let mut ui = app(&host);
    let old = ui.region("history").unwrap().region.area;
    host.metrics.sizes.insert("status".into(), Extent::rows(5));
    ui.refresh(&host, area(16)).unwrap();
    let mut via_key = ui.clone();
    let current = ui.region("history").unwrap().region.area;
    assert_ne!(old.y, current.y);
    assert_eq!(ui.click(old.x, old.y).effect, Effect::Unhandled);
    let result = ui.click(current.x, current.y);
    assert_eq!(
        result.target,
        Some(Address::node("history").occurrence("a"))
    );
    via_key.enter("history");
    via_key.dispatch(Key::BackTab);
    assert_eq!(via_key.dispatch(Key::Enter), result);
    assert_eq!(ui.snapshot(), via_key.snapshot());
    let last = ui.region("history").unwrap().region.area;
    assert_eq!(
        ui.click(last.x, last.y + last.height - 1).effect,
        Effect::Unhandled
    );
    let mut bad = host.clone();
    let first = bad.entries["jobs"][0].clone();
    bad.entries.get_mut("jobs").unwrap().push(first);
    let before = ui.fingerprint();
    assert!(ui.reconcile(layout(true), &bad, area(1)).is_err());
    assert_eq!(before, ui.fingerprint());
}
#[test]
fn identical_views_with_different_return_paths_or_child_rows_stay_distinct() {
    let mut host = inputs(true);
    host.metrics.flags.insert("extra".into(), true);
    let mut direct = app(&host);
    let mut via = direct.clone();
    direct.enter("history");
    via.enter("plan");
    via.enter("history");
    assert_eq!(direct.snapshot(), via.snapshot());
    assert_ne!(direct.fingerprint(), via.fingerprint());
    via.back();
    assert_eq!(via.focused(), Some("plan"));
    via.visit("history");
    assert_eq!(direct.fingerprint(), via.fingerprint());
    let child = Address::node("history").occurrence("a");
    via.remember(&child, 3);
    assert_ne!(direct.fingerprint(), via.fingerprint());
    assert_eq!(direct.snapshot(), via.snapshot());
}

#[test]
fn nested_frames_and_changed_bindings_cannot_inherit_an_unrelated_recipient() {
    let names = Bindings::from([
        ("one", Source::Entries),
        ("two", Source::Entries),
        ("draft", Source::Editor),
        ("outside", Source::Host),
    ]);
    let build = |source: &str| {
        Definition::new(Node::frame(
            "root",
            [
                Node::frame(
                    "middle",
                    [
                        Node::accordion("inner", source, Policy::default()).at(Slot::Body),
                        Node::host("table", "outside").at(Slot::Footer),
                    ],
                )
                .at(Slot::Body),
                Node::input("input", "draft", 2).at(Slot::Footer),
            ],
        ))
        .bind(&names)
        .unwrap()
    };
    let mut ui = Runtime::new(build("one"), "input");
    let mut host = inputs(true);
    for name in ["one", "two"] {
        host.entries
            .insert(name.into(), host.entries["jobs"].clone());
    }
    ui.refresh(&host, area(12)).unwrap();
    ui.enter("inner");
    assert_eq!(
        ui.focus_path(),
        ["root", "middle", "inner"].map(Address::node)
    );
    ui.dispatch(Key::Right);
    ui.reconcile(build("two"), &host, area(10)).unwrap();
    assert_eq!(ui.focused(), Some("input"));
    assert_eq!(ui.list("inner").unwrap().reading("b").unwrap().manual, None);
    assert!(ui.enter("table"));
    assert_eq!(ui.dispatch(Key::Enter).effect, Effect::Host(Key::Enter));
    assert_eq!(ui.dispatch(Key::Esc).effect, Effect::Returned);
    assert_eq!(ui.dispatch(Key::Esc).effect, Effect::Leave);
}

#[cfg(feature = "ratatui")]
#[test]
fn optional_view_paints_and_hits_the_same_offset_rectangles() {
    use ratatui::{backend::TestBackend, widgets::Paragraph, Terminal};
    let mut runtime = app(&inputs(true));
    let mut term = Terminal::new(TestBackend::new(42, 14)).unwrap();
    for height in [0, 1, 6, 12] {
        let area = ratatui::layout::Rect::new(3, 1, 34, height);
        term.draw(|frame| {
            runtime.draw(frame, area, |canvas, r, p, list| {
                let text = if list.is_some() {
                    "> inspect"
                } else {
                    p.label.as_str()
                };
                canvas.render_widget(Paragraph::new(text), r);
            });
        })
        .unwrap();
        let r = runtime.region("history").unwrap().region.area;
        let buf = term.backend().buffer();
        assert_eq!(buf[(2, 1)].symbol(), " ");
        if r.height > 0 {
            assert_eq!(buf[(r.x, r.y)].symbol(), ">");
            assert_eq!(
                runtime.click(r.x, r.y).target,
                Some(Address::node("history").occurrence("a"))
            );
        }
    }
}

#[test]
fn expired_and_mixed_entries_expose_notices_offsets_and_visible_actions() {
    let mut host = inputs(true);
    host.entries.insert(
        "jobs".into(),
        vec![
            Entry::Activity(Item::new("old", "Test", "expired")),
            Entry::Text(Item::new("reply", "Assistant", "").detail("answer", 2)),
            Entry::Authored(Item::new("user", "User", "").detail("request", 32)),
        ],
    );
    let mut ui = app(&host);
    let hist = Address::node("history");
    let user = hist.clone().occurrence("user");
    ui.enter("history");
    assert_eq!(
        ui.snapshot().notices,
        [Notice::Unavailable(hist.occurrence("old"))]
    );
    assert_eq!(ui.list("history").unwrap().natural_rows(), 6);
    assert!(ui.snapshot().actions.contains(&Capability::Toggle));
    ui.dispatch(Key::Right);
    assert!(ui.restore_row(&user, "request", 4));
    assert_eq!(ui.list("history").unwrap().window("user").unwrap().start, 4);
    ui.dispatch(Key::Left);
    ui.dispatch(Key::BackTab);
    assert!(!ui.snapshot().actions.contains(&Capability::Toggle));
    assert_eq!(ui.dispatch(Key::Enter).effect, Effect::Unhandled);
    for h in 0..=6 {
        ui.resize(area(h));
        let snap = ui.snapshot();
        assert_eq!(snap.focus.last().unwrap().node, "history");
        for region in snap.regions {
            assert!(region.region.rows.len() <= usize::from(region.region.area.height));
        }
    }
}

#[test]
fn remapping_an_accordion_never_rebinds_the_editor_or_leaks_into_a_child() {
    use newtui::components::accordion::Command;
    let mut ui = app(&inputs(false));
    let mut keys = Command::bindings();
    keys.replace(Command::Back, [Key::Char('q')]);
    keys.replace(Command::Previous, [Key::Char('k')]);
    keys.replace(Command::Toggle, [Key::Char('o')]);
    keys.replace(Command::EnterChild, [Key::Char('v')]);

    assert_eq!(
        ui.dispatch_with(Key::Char('o'), &keys).effect,
        Effect::Blocked
    );
    assert_eq!(ui.list_command(Command::Toggle).effect, Effect::Unhandled);
    assert!(ui.enter("history"));
    assert_eq!(ui.dispatch_with(Key::Esc, &keys).effect, Effect::Unhandled);
    assert_eq!(
        ui.dispatch_with(Key::Enter, &keys).effect,
        Effect::Unhandled
    );
    ui.dispatch_with(Key::Char('k'), &keys);
    assert!(matches!(
        ui.dispatch_with(Key::Char('o'), &keys).effect,
        Effect::List(Action::Expansion { open: true, .. })
    ));
    ui.dispatch_with(Key::Char('v'), &keys);
    for key in [Key::Esc, Key::Char('k'), Key::Enter] {
        let response = ui.dispatch_with(key, &keys);
        assert_eq!(response.effect, Effect::Child(key));
        assert_eq!(
            response.target,
            Some(Address::node("history").occurrence("a"))
        );
    }
    assert_eq!(
        ui.dispatch_with(Key::Char('q'), &keys).effect,
        Effect::Returned
    );
    assert_eq!(ui.focused(), Some("history"));
    assert_eq!(ui.list_command(Command::Back).effect, Effect::Returned);
    assert_eq!(ui.focused(), Some("editor"));
    ui.refresh(&inputs(true), area(20)).unwrap();
    for key in [Key::Char('o'), Key::Char('k'), Key::Char('q')] {
        assert_eq!(ui.dispatch_with(key, &keys).effect, Effect::Edit(key));
    }
    assert_eq!(ui.list_command(Command::Toggle).effect, Effect::Unhandled);
    assert_eq!(ui.dispatch_with(Key::Enter, &keys).effect, Effect::Submit);
}
