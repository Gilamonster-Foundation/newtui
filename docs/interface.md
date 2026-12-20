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
