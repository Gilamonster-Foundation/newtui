<img src="docs/logos/newtui-logo_128.png" alt="" width="88" align="right" />

# NewtUI

Build terminal interfaces in Rust. Declare a screen in **Rust, YAML or JSON**,
bind it to your data and choose the keys. NewtUI manages layout, focus and
input routing. Your application draws the screen and acts on the results.

[Widget catalog](docs/WIDGETS.md) · [Interface guide](docs/interface.md) ·
[API examples](docs/CATALOG.md) · [What’s new](CHANGELOG.md) · [crates.io](https://crates.io/crates/newtui)

[![Moving a review dialog, scrolling a runbook and confirming the edit inside an accordion](demos/dialog.gif)](demos/README.md#try-the-review-dialog)

Run `just dialog` from this checkout. Drag the bottom scrollbar to read
line 09, then press F2 to put the same prompt inside the activity list.
Choosing **Apply** returns `Completed(Apply)` to the example. It leaves
the file untouched. [See the layout](demos/layouts/dialog.yaml).

## Declare a screen

```sh
cargo add newtui@0.2.0
```

Keep a prompt visible while the history above it scrolls. Each control
names a source. Binding checks those names and types before the first draw.

```rust
use newtui::interface::{Bindings, Definition, Node, Policy, Slot, Source};

let screen = Definition::new(Node::frame("session", [
    Node::accordion("history", "events", Policy::default()).at(Slot::Body),
    Node::input("prompt", "draft", 3).at(Slot::Footer),
]));

let sources = Bindings::from([
    ("events", Source::Entries),
    ("draft", Source::Editor),
]);
let layout = screen.bind(&sources).unwrap();
assert!(layout.node("prompt").is_some());
```

[Mount the layout](docs/interface.md#route-events-through-the-bound-tree)
or try a complete session in [YAML](demos/layouts/session.yaml) or
[JSON](demos/layouts/session.json). The default Rust core has no runtime
dependencies. Enable only the features your host needs.

| Cargo feature | What it adds |
| --- | --- |
| [`layout-documents`](docs/interface.md#optional-json-and-yaml-layouts) | Read and write checked JSON and YAML layouts |
| [`editor`](docs/interface.md#embed-one-editor-per-field) | Embed Emacs, Nano or Vi editing in a prompt, filter or form |
| [`ratatui`](docs/renderer-compatibility.md) | Render views and widgets in a Ratatui 0.30 application |

## Run the demos

From a checkout with [just](https://just.systems/) installed, try any of
these offline examples. Press Ctrl+C to exit.

```sh
just catalog --layout demos/layouts/session.yaml
just catalog --item deployment --bind next=j --bind previous=k
just editor
just dialog
just catalog --item core_grid --animate
```

[Remap the shortcuts](demos/README.md#change-the-keys), [edit a layout](demos/README.md#change-a-layout)
or [browse recordings](docs/WIDGETS.md) of pickers, document tabs,
linked panes, diffs and charts.

## Use the core

A custom [`Component`](src/component.rs) handles keys and returns a
[`View`](src/view.rs). The [`Explorer`](src/explore.rs) drives it without
a terminal. Here a volume dial must keep its selection in range, move
only adjustable values and close without applying on Escape.

```rust
use newtui::{properties, Component, Explorer, Fingerprint, Flow, Key, Row, View};

struct Volume { level: u8 }

impl Component for Volume {
    fn handle(&mut self, key: Key) -> Flow {
        match key {
            Key::Left => { self.level = self.level.saturating_sub(10); Flow::Stay }
            Key::Right => { self.level = (self.level + 10).min(100); Flow::Stay }
            Key::Enter => Flow::Close(true),
            Key::Esc => Flow::Close(false),
            _ => Flow::Stay,
        }
    }

    fn view(&self) -> View {
        View::titled("volume")
            .row(Row::new("level", self.level.to_string()).adjustable().selected())
    }

    fn fingerprint(&self) -> Fingerprint { Fingerprint::of_view(&self.view()) }
}

let report = Explorer::new(Key::navigation())
    .explore(|| Volume { level: 50 }, &[
        &properties::selection_is_always_in_range(),
        &properties::escape_always_closes_without_applying(),
        &properties::only_adjustable_rows_move(),
    ]);

assert!(report.is_clean(), "{report}");
```

The search covers the keys you supply and the states your fingerprint
distinguishes. `report.is_clean()` also requires completion within the
search limits. Include `Key::Other` to test an unmapped key. The
[testing guide](docs/testing-model.md) explains the guarantees.

[Python examples](examples/python/README.md) · [Portable test corpus](docs/corpus.md) ·
[Development plan](docs/PLAN.md) · Rust 1.88+ · [Apache-2.0](LICENSE)
