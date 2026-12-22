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

## Embed one editor per field

Enable `editor` to use the same widget in a chat prompt, a search bar or a
form. The default build still has no runtime dependencies. Add `ratatui` for
the terminal adapter if your host already receives Crossterm events.

```rust
# #[cfg(all(feature = "editor", feature = "ratatui"))]
# {
use newtui::editor::{ctrl, Bindings, Command, Edit, Editor, Step};
use ratatui::{buffer::Buffer, layout::Rect, widgets::{Block, Widget}};

let mut prompt = Editor::new(Edit::Vi);
let mut target = Editor::single_line(Edit::Nano);
let mut label = Editor::single_line(Edit::Emacs);
prompt.insert("Compare the logs");
target.set_text("eu-west");
label.set_placeholder("Deployment name");

let mut keys = Bindings::default();
keys.replace(Command::Submit, [ctrl('s')]);
if prompt.handle_with(ctrl('s'), &keys) == Step::Submit {
    let request = prompt.text();
    // Validate and accept in the host before clearing the draft.
    assert_eq!(request, "Compare the logs");
}

// Any parent widget can grant a child its inner rectangle.
let outer = Rect::new(2, 1, 32, 6);
let block = Block::bordered().title("Prompt");
let inner = block.inner(outer);
let mut buf = Buffer::empty(Rect::new(0, 0, 40, 8));
block.render(outer, &mut buf);
(&prompt).render(inner, &mut buf);
# }
```

On a frame, call `frame.render_widget(&prompt, inner)`. Keep the instance
between draws. Send key presses and repeats only to the focused, enabled
instance. In a bound layout, check `ui.focused()` and the placement's
`enabled` flag first. Let the editor handle a pending Vi command or Escape
before asking the parent to leave a region. Deliver a bracketed paste as
one `insert`. Single-line fields replace line endings with spaces.

| Need | API |
|---|---|
| Use the preset | `editor.handle(event.into())` with both features, or build an `editor::Input` |
| Customize or omit keys | `Bindings::default()`, `Bindings::new()` and `handle_with` |
| Remap a motion only in Normal and Visual modes | `keys.normal.replace(Command::Key(press(Key::Char('h'))), [press(Key::Char('z'))])` using `editor::{press, Key}` |
| Position the caret from a pointer | `editor.click(inner, column, row)` takes absolute cells and the last rendered rectangle. It accounts for scrolling, soft wrapping and wide characters. |
| Change the editing preset in place | `set_mode(Edit::Emacs)` preserves text, undo and cursor |
| Render a host-specific gutter | `lines`, `cursor`, `cursor_byte`, `selection_bytes`, `mode`, `ex`, `confirming` |
| Keep a Vi session across mounts | `take_vi` and `restore_vi` move the modal state without copying text |
| Validate or cancel | Respond to `Step::Submit`, `SubmitQuit`, `Eof` and `Tab` in the parent |

The editor implements the prompt editing commands from Newt Agent, including
Vi counts, operators, character searches, jumps and the local `:` line.
It also supports characterwise Visual selection with `v`. `:w` requests
acceptance. `:wq` asks for confirmation and `:q` requests exit. No command
opens a file, executes a shell or takes ownership of the terminal.
The host owns mouse capture and routing. For instance, enable Crossterm's
`EnableMouseCapture` on entry, forward left-button presses over enabled
fields, and pair it with `DisableMouseCapture` on exit. For custom rendering,
map cells back to source text and call `set_cursor_byte`.
The [form example](../newtui-catalog/src/live/render/fields.rs) shows how
to place three independently styled editors inside one container.

## Open a dialog

Try the [Newt Agent example](../newtui-catalog/examples/dialog/main.rs)
with `cargo run --locked -p newtui-catalog --example dialog`. It simulates
a review and prints the returned value. The host never writes the sample file.

1. Use `Node::with_dialog` or the optional `dialog` field in
   [dialog.yaml](../demos/layouts/dialog.yaml). Each block names a
   `Source::Host` binding. Keep its text in the application. Each response
   has a display label and a distinct value. The `on_close` symbol describes
   dismissal, including Escape when bound.
2. Call `Dialog::open(&mut runtime, address, resolve)`. Resolve each symbol
   to `Some(T)` for your own result type. An unknown symbol fails before
   focus changes. Use `Address::node("activity").occurrence("review")`
   for an interactive child of the accordion.
3. Call `project` before the first draw and after handling an event. Measure
   each block at its granted width, returning the widest line and the number
   of visual rows. Use the same wrapping rules when drawing. The example
   uses the established Markdown renderer and displays preformatted text
   literally, preserving indentation and markup characters.
4. Route input through the open dialog. Pass your own map to `key`, pass
   both maps to `key_with`, or send logical commands. `Command::bindings()`
   offers starting values. Modal dialogs consume outside events. A
   non-modal dialog can release focus to the underlying runtime. Apply only
   the `Step::Background` intent that it returns.
5. On `Step::Completed(value)` or `Step::Closed(value)`, drop the session and
   decide how to handle the value. A session returns at most one result.

`placement: screen` uses the viewport. `placement: parent` uses a leaf or the
visible rows of an addressed child. Positive cell sizes and percentages
from 1 to 100 clamp to the available rectangle. Choose `alignment: center`
or `alignment: top_left` for the initial position.

Set `draggable: true` to let the user move the window by its title. Omitting
it keeps the title fixed. The `resizable` option controls the corner
separately. A centered window grows around its center until moved. After
a move it resizes from its new top left. The dialog stays inside its screen
or parent, and remembers the chosen offset relative to that parent while the
terminal shrinks. Use `reset_position()` to restore the original alignment
without changing the size, selection or scroll offsets. Pointer positions
are live session state and stay out of exported layouts.

Each block gets a row where possible, then
extra rows in declaration order up to `max_rows`. `max_columns` defaults to
the inner width. Clipped blocks retain their scroll positions. In a narrow
view, the response strip pages around the selection. An invisible response
cannot be confirmed. If the bound child disappears or its source changes,
the prompt can still be dismissed.

### Lay out dialog buttons

The default is a single horizontal row. Call `set_response_layout` on the
open dialog to opt into page controls and choose a layout. Use
`ResponseLayout::Horizontal` for a row, `ResponseLayout::Vertical` for a
column, or `ResponseLayout::Auto { min_width }` to switch on resize.
Set `min_width` to the widest label in terminal cells including the cursor
and padding. Automatic layout uses a column if any slot would be narrower
than that width or 12 cells. A column takes at most half the interior,
with at least one row for buttons when they fit.

Project again after a change. Paint each visible `projection.buttons`
entry once at `button.area`, using `button.index` to find the response.
Use `response_axis()` for alignment and `response_rows()` for the reserved
height. When `response_page()` returns a page, draw arrows on its
`previous` and `next` targets where present. `Dialog::click` on either
target reveals the adjacent page. `Command::Next` and `Command::Previous`
also move through hidden choices. Only accepting or clicking a response
returns its value. Resizing preserves the selection.

### Choose the scrollbar and pointer behavior

Call `dialog.set_scrollbars(styles)` before projection. In
`newtui::interface::scrollbar::Scrollbars`, set `vertical` and `horizontal`
independently to `Some(Symbols { arrows, track, thumb })`. Both default to
`None`. Use [one-cell glyphs](CATALOG.md#dialogs-and-scrollbars). The first
arrow steps toward the start, the second toward the end. Set `arrows` to
`None` for an uninterrupted track. Bars shorter than four cells omit arrows.

The vertical bar occupies the right border. The horizontal bar sits directly
under each unwrapped block with hidden columns. It uses one extra row when
available beyond `max_rows`. In a short dialog it shares the block's row
budget, always leaving at least one line of text. A fitting block needs no
bar. Reproject after changing the theme or size.

For each block, iterate `projection.scrollbars(i)`. Paint the cells of
`bar.area()` using `bar.hit(x, y)` and `bar.symbols.glyph(part)`. Use
`projection.scrollbar(i, Axis::Horizontal)` to query just the bottom bar.
The host chooses the colors.

| Host event | Dialog call |
| --- | --- |
| Primary button down | `click(x, y)` focuses a block, steps one row or column on an arrow, seeks on the track, grabs the title, thumb or corner, or activates a visible button |
| Held primary button moves | `drag(x, y)` continues the original gesture, including outside the gutter |
| Release or lost focus | `release()` ends capture without a second click |
| Wheel | `wheel(x, y, rows)` scrolls the pointed block. Over its bottom bar, the same wheel pans horizontally. Forward the event elsewhere only when it returns `false` |
| Horizontal or diagonal scroll | `scroll_at(x, y, rows, columns)` applies both deltas. Wrapping keeps a block at column zero |
| Viewport changes | `resize(area)` cancels a drag. Measure again before the next press |

In the example, F2 changes placement, F3 toggles modality, F4 toggles
literal wrapping, F5 reopens and F6 moves between the draft and a non-modal
dialog. F7 switches both bars in place and F8 restores the starting
alignment. Try `--scrollbar '^v<>|#'` for custom up, down, left, right,
track and thumb characters. With `--scrollbar '^v|#'` the horizontal arrows
default to ◀ and ▶. Use `--scrollbar '.@'` to omit all arrows.

When the end of line 09 is clipped, drag the bottom thumb to the right.
The footer shows the visible columns. Ctrl+H and Ctrl+L also pan, as do a
horizontal wheel or Shift+wheel if the terminal forwards them. Try
`--bind pan-left=a --bind pan-right=d` or `--bind accept=y --bind close=q`
to change the keys.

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
`normal` (default), `status`, `human`, `input` or `muted`. An optional
[`dialog`](#open-a-dialog) attaches a prompt to this node.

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
