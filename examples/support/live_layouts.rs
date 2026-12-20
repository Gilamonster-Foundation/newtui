//! Rust counterparts of the two live catalog layouts.
use newtui::interface::{Bindings, Definition, Node, Pin, Policy, Role, Slot, Source};

pub fn bindings() -> Bindings {
    Bindings::from([
        ("status", Source::Status),
        ("events", Source::Entries),
        ("hosts", Source::Entries),
        ("steps", Source::Entries),
        ("ready", Source::Flag),
        ("draft", Source::Editor),
        ("filter", Source::Editor),
    ])
}

pub fn session() -> Definition {
    Definition::new(Node::frame(
        "session",
        [
            Node::status("banner", "status", Pin::OnReach).at(Slot::Header),
            Node::accordion("history", "events", Policy::default()).at(Slot::Body),
            Node::accordion(
                "plan",
                "steps",
                Policy {
                    hide_when_empty: true,
                    ..Policy::default()
                },
            )
            .at(Slot::AboveInput),
            Node::gated_input("prompt", "draft", 3, "ready")
                .style(Role::Input)
                .at(Slot::Footer),
        ],
    ))
}

pub fn deployment() -> Definition {
    Definition::new(Node::frame(
        "console",
        [
            Node::status("banner", "status", Pin::Scroll).at(Slot::Header),
            Node::accordion("history", "hosts", Policy::default()).at(Slot::Body),
            Node::input("query", "filter", 1)
                .style(Role::Input)
                .at(Slot::Footer),
        ],
    ))
}
