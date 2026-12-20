//! Key choices live with the host, separate from a component's state.
use newtui::{
    components::accordion::{Accordion, AccordionSpec, Action, Command, Item},
    Key, Keymap,
};

#[test]
fn a_builder_can_start_empty_and_use_its_own_input_type_and_actions() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Request {
        Inspect,
        Answer,
    }
    let mut keys = Keymap::new();
    assert_eq!(keys.bind("F5", Request::Inspect), None);
    assert_eq!(keys.bind("F7", Request::Answer), None);
    assert_eq!(keys.bind("F7", Request::Inspect), Some(Request::Answer));
    assert_eq!(keys.keys_for(&Request::Answer).count(), 0);
    assert_eq!(
        keys.keys_for(&Request::Inspect)
            .copied()
            .collect::<Vec<_>>(),
        ["F5", "F7"]
    );
    keys.replace(Request::Inspect, ["Ctrl+O", "F6"]);
    assert_eq!(keys.get(&"F5"), None);
    assert_eq!(keys.get(&"F7"), None);
    assert_eq!(keys.unbind(&"Ctrl+O"), Some(Request::Inspect));
    assert_eq!(keys.keys_for(&Request::Inspect).next(), Some(&"F6"));
    keys.replace(Request::Inspect, []);
    assert_eq!(keys.get(&"F6"), None);
}

fn list() -> Accordion {
    Accordion::new(
        AccordionSpec::new(10, 4),
        [
            Item::new("first", "First", "").child("checks", 20),
            Item::new("last", "Last", "").detail("log", 10),
        ],
    )
    .unwrap()
}

#[test]
fn a_replacement_retires_all_default_aliases_and_owns_the_help_text() {
    let mut keys = Command::bindings();
    keys.replace(Command::Toggle, [Key::Char('o')]);
    keys.replace(Command::EnterChild, [Key::Char('v')]);
    keys.replace(Command::Follow, [Key::Char('g')]);
    keys.replace(Command::Back, [Key::Char('q')]);
    let mut list = list();
    list.command(Command::Previous);
    for key in [Key::Enter, Key::Char(' '), Key::End, Key::Esc] {
        assert_eq!(list.dispatch_with(key, &keys), Action::Ignored);
    }
    assert!(list.view_with(&keys).footer.contains('g'));
    assert!(!list.view_with(&keys).footer.contains("End"));
    assert!(matches!(
        list.dispatch_with(Key::Char('o'), &keys),
        Action::Expansion { open: true, .. }
    ));
    assert_eq!(list.dispatch_with(Key::Char('i'), &keys), Action::Ignored);
    assert!(matches!(
        list.dispatch_with(Key::Char('v'), &keys),
        Action::Entered(_)
    ));
    assert!(list.view_with(&keys).footer.contains('q'));
    assert!(!list.view_with(&keys).footer.contains("Esc"));
    // The child receives the physical keys, including a retired escape.
    for key in [Key::Esc, Key::Char('o'), Key::Enter] {
        assert_eq!(
            list.dispatch_with(key, &keys),
            Action::Child {
                id: "first".into(),
                key
            }
        );
    }
    assert_eq!(list.command(Command::Follow), Action::Ignored);
    assert_eq!(list.dispatch_with(Key::Char('q'), &keys), Action::Returned);
    assert_eq!(list.dispatch_with(Key::Char('g'), &keys), Action::Following);
    assert_eq!(list.dispatch_with(Key::Char('q'), &keys), Action::Leave);
}

#[test]
fn logical_commands_need_no_synthetic_key_or_default_shortcut() {
    let mut list = list();
    let none = Keymap::new();
    list.command(Command::Previous);
    assert_eq!(list.dispatch_with(Key::Right, &none), Action::Ignored);
    assert_eq!(list.view_with(&none).footer, "Reading");
    assert!(matches!(
        list.command(Command::Expand),
        Action::Expansion { open: true, .. }
    ));
    assert!(matches!(
        list.command(Command::EnterChild),
        Action::Entered(_)
    ));
    assert_eq!(list.view_with(&none).footer, "Inside detail");
    assert_eq!(list.command(Command::Back), Action::Returned);
    assert_eq!(list.command(Command::Back), Action::Leave);
}
