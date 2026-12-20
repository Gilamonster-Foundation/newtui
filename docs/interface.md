# Assemble a screen from components

A definition names inputs. The host supplies their values, draws them and
decides what a user action means. The [session and deployment
fixtures](../examples/support/live_layouts.rs) use only the default Rust core.

```rust
use newtui::interface::{Bindings, Definition, Node, Pin, Policy, Slot, Source};

let bindings = Bindings::from([
    ("status", Source::Status),
    ("events", Source::Entries),
    ("ready", Source::Flag),
    ("draft", Source::Editor),
]);
let layout = Definition::new(Node::frame("session", [
    Node::status("banner", "status", Pin::OnReach).at(Slot::Header),
    Node::accordion("history", "events", Policy::default()).at(Slot::Body),
    Node::gated_input("prompt", "draft", 3, "ready").at(Slot::Footer),
]));
let active = layout.bind(&bindings)?;
let target = active.node("history").unwrap().address().occurrence("task-7");
assert_eq!(target.node, "history");
# Ok::<(), newtui::interface::Invalid>(())
```

A version 1 root can be a single control. Inside a frame, each direct child
occupies one slot and each slot accepts at most one child.

| Slot | Accepted controls |
| --- | --- |
| Header | Status, host |
| Body | Any control, including a nested frame |
| AboveInput | Any control, including a nested frame |
| Footer | Input, host |

Child order is the declared traversal order. Slots determine screen position.
A host can mount the same source twice, for example in two nested frames.
Keep the node IDs distinct and stable when editing labels or moving nodes.
The pair of a node ID and an occurrence key addresses one item. A body
handle may be shared across several occurrences.

Declare a source even when its list is empty. Binding validates the entire
tree, including hidden branches. Flags for visibility and input readiness
are separate. A disabled editor still has a place on screen.
`Bound::replace` validates first and returns the failing field and reason
on error. The active tree stays usable.

Use `cargo test --test interface_definition --test leaf` to check the
examples, malformed replacements and dependency boundary.

## Route events through the bound tree

Keep the editor buffer and retained content in the host. Pass measurements,
boolean flags and lightweight entries to `Runtime::refresh` in the same update.
Use `Entry::Authored` for previews, `Entry::Activity` for output and
`Entry::Text` for full scrollable text. Measurements are keyed by source.
Frame anchors are keyed by frame ID. Set `Anchor::Flow(0)` to revisit the
full banner or `Anchor::Body(0)` to stay in the compact view.

```rust
use newtui::{Key, layout::Rect, interface::{
    Bindings, Definition, Node, Policy, Slot, Source,
    runtime::{Effect, Inputs, Runtime},
}};
let layout = Definition::new(Node::frame("screen", [
    Node::accordion("jobs", "runs", Policy::default()).at(Slot::Body),
    Node::gated_input("input", "draft", 3, "ready").at(Slot::Footer),
])).bind(&Bindings::from([
    ("runs", Source::Entries), ("draft", Source::Editor), ("ready", Source::Flag),
]))?;
let mut ui = Runtime::new(layout, "input");
let mut inputs = Inputs::default();
let screen = Rect { x: 0, y: 0, width: 60, height: 15 };
ui.refresh(&inputs, screen)?;
assert_eq!(ui.dispatch(Key::Enter).effect, Effect::Blocked);
ui.enter("jobs");
inputs.metrics.flags.insert("ready".into(), true);
ui.refresh(&inputs, screen)?;
assert_eq!(ui.focused(), Some("jobs"));
assert_eq!(ui.dispatch(Key::Esc).effect, Effect::Returned);
assert_eq!(ui.dispatch(Key::Enter).effect, Effect::Submit);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Handle interrupts, approvals and shortcuts before calling `dispatch`.
Bind `enter` to visit a control with a return destination, `visit` to move
between peers, and `back` or Esc to unwind one level. Inside a list,
Tab selects the next occurrence, Right opens and **i** enters an interactive
body. Route `Effect::Child` by its full address. A host can use `remember`
to store a table cursor per occurrence. Only `Effect::Submit` requests a
send. The host decides whether to accept it and clear the buffer.

Use `snapshot` for visible ranges, available actions, focus and notices.
`resize` reprojects unchanged measurements. Rewrap and `refresh` on a
width change, then `restore_row` from a retained source position. With
the optional `ratatui` feature, `draw` gives the host one rectangle per
control. Choose ASCII markers such as `>` and `v` and map each semantic
role to the user's palette. `click` reads those same assignments.

`reconcile` applies new bindings and measurements atomically. Compatible
IDs retain their choices even when reordered or hidden. Changed sources
and replaced children lose their old reading state. An invalid update
leaves the previous layout usable.
