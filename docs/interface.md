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

## Mount one control

Pass any one of these nodes to `Definition::new` without assigning a slot.
Bind its named sources and call `Runtime::refresh` with the available area.
The same node can later occupy a slot via `.at(Slot::Body)`.

| Constructor | Host input and result |
| --- | --- |
| `Node::status("banner", "status", Pin::OnReach)` | Supply a measured height for `status` and paint the assigned rows. Pinning takes effect inside a frame. |
| `Node::accordion("history", "events", Policy::default())` | Pass ordered entries under `events`. Use `list("history").unwrap().layout()` for the visible headers and body row indices. |
| `Node::accordion("plan", "steps", Policy::default())` | A second instance has its own expansion and reading positions. Use `hide_when_empty` to release its space. |
| `Node::gated_input("prompt", "draft", 3, "ready")` | Supply the wrapped height, cursor row and readiness flag. Route edits and accepted submissions to the host editor. |
| `Node::input("query", "filter", 1)` | An always-enabled editor works as the deployment filter. |
| `Node::host("results", "checks")` | Register a host source. Handle forwarded keys and clicks in that control. |
| `Node::frame("screen", children)` | Assign slots to children. Read the resulting disjoint regions in the runtime snapshot. |

For a table *inside* an activity, use `Item::child` and the child routing
below. The [catalog replay](../demos/README.md#replay-and-verify) uses this
form for Amsterdam. The [two Rust fixtures](../examples/support/live_layouts.rs)
show the full bindings.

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

## Choose the controls

Use the default list keys, replace a few, or start with `Keymap::new()`.
Keep one map per focus target. A host can use its own event type in
`Keymap<K, A>` and call `Runtime::list_command` or `Accordion::command`
directly. This also works for mouse menus, function keys and key chords.

```rust
use newtui::{Key, components::accordion::{Accordion, AccordionSpec, Command, Item}};

let mut keys = Command::bindings();
keys.replace(Command::Next, [Key::Char('j'), Key::Tab]);
keys.replace(Command::Previous, [Key::Char('k')]);
keys.replace(Command::Toggle, [Key::Char('o')]); // retires Enter and Space
keys.replace(Command::Back, [Key::Char('q')]);
keys.replace(Command::Follow, []); // no shortcut

let mut list = Accordion::new(AccordionSpec::new(8, 4), [
    Item::new("task", "Check rollout", "").detail("log", 12),
]).unwrap();
list.dispatch_with(Key::Char('o'), &keys);
assert!(list.reading("task").unwrap().expanded);
let view = list.view_with(&keys);
assert_eq!(view.footer, "Reading");
```

Use `bind` to add an alias or reassign a key, `unbind` to remove one and
`keys_for` to build help in binding order. `Runtime::dispatch_with(key, &keys)`
uses this map only in lists. The input still receives `j` and `k` as text.
An entered child receives the original key except for the list's Back
binding. For a child with its own modal editor, handle the mode's Escape
first and pass a Back request to the parent when the child is ready to leave.
The map belongs to the host and survives changing a layout.

## Optional JSON and YAML layouts

Typed Rust hosts need no features. For documents enable `layout-documents`
on `newtui`. Give the adapter one string and your existing binding declarations.
Only apply the returned `Bound` after validation succeeds.

```rust
# #[cfg(feature = "layout-documents")]
# {
use newtui::interface::{Bindings, Source, documents::{read, write, Format}};
let sources = Bindings::from([("query", Source::Editor)]);
let yaml = "version: 1\nroot: {id: filter, kind: input, source: query}";
let screen = read(yaml, Format::Yaml, &sources).unwrap();
let json = write(&screen, Format::Json).unwrap();
assert_eq!(screen, read(&json, Format::Json, &sources).unwrap());
# }
```

Version 1 has two top-level fields, `version` and `root`. Each node has a
unique `id` and a `kind`. A child needs one `slot` from `header`, `body`,
`above_input` and `footer`. The root omits it. Optional common fields are
`label` for literal text, `visible` for a named flag and `role` for
`normal` (default), `status`, `human`, `input` or `muted`.

| Kind | Required data | Optional fields and defaults |
| --- | --- | --- |
| `frame` | Ordered `children` array | None |
| `status` | Status `source` | `pin` is `on_reach` or `scroll`, default `on_reach` |
| `accordion` | Entries `source` | `window_percent` from 1 to 100, default 40. `preview_rows` defaults to 3, with 0 showing all. `hide_when_empty` defaults to false. |
| `input` | Editor `source` | Positive `max_rows` defaults to 1. `enabled` names a flag. Omit it for an always-enabled editor. |
| `host` | Custom `source` | None |

Omit unused fields. The adapter rejects unknown or repeated fields, nulls,
incompatible properties and multiple documents. `Error::Syntax` includes a
path and parser location where available. `Error::Invalid` carries a field
path and reason, including missing or mismatched bindings. Loaders never
interpret labels as commands, fetch includes or read files. The catalog
reads its selected local file. An export contains only the description.
Both syntaxes use the same normalized definition and content ID.

Compare [session JSON](../demos/layouts/session.json) and
[session YAML](../demos/layouts/session.yaml) with
[deployment JSON](../demos/layouts/deployment.json) and
[deployment YAML](../demos/layouts/deployment.yaml). Run
`cargo test --features layout-documents --test layout_traces` for the
headless interaction comparison and `cargo test --test leaf` for the
default dependency check.
