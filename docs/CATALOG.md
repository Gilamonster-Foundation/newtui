# Component, widget, and layout catalogue

Find a [visual example](WIDGETS.md) or use the Rust examples below.
The [testing model](testing-model.md) explains how the library checks
controls, display widgets and layouts.

## Declarative interfaces

Use `newtui::interface` to name controls and the data each one expects.
A [frame](#frame--vertical-frame) assigns space to the header, body,
area above the input and footer. A bound tree routes keys and pointer
events to the focused or clicked control. The host supplies data, paints
the resulting rectangles and decides what to do with each intent.

| Start with | Run from the checkout | Inspect |
| --- | --- | --- |
| Session with scrolling history and a prompt | `just catalog --layout demos/layouts/session.yaml` | [YAML](../demos/layouts/session.yaml) · [JSON](../demos/layouts/session.json) |
| Deployment checks and a filter | `just catalog --layout demos/layouts/deployment.json` | [JSON](../demos/layouts/deployment.json) · [YAML](../demos/layouts/deployment.yaml) |
| Editable fields in a live session | `just editor` | [Editor controls](#embedded-editors) |
| A typed review prompt | `just dialog` | [Dialog YAML](../demos/layouts/dialog.yaml) · [Scrolling and dragging](#dialogs-and-scrollbars) |

Typed Rust definitions need no features. With `layout-documents`, the
host can supply JSON or YAML text to `documents::read`. The same binding
checks apply. For example, a misspelled source leaves the active screen
usable when the host tries to replace it.

```rust
use newtui::interface::{Bindings, Definition, Node, Source};

let sources = Bindings::from([("draft", Source::Editor)]);
let prompt = |source| Definition::new(Node::input("prompt", source, 3));
let mut active = prompt("draft").bind(&sources).unwrap();

assert!(active.replace(prompt("draf"), &sources).is_err());
assert_eq!(active.node("prompt").unwrap().control.source(), Some("draft"));
```

See the [binding and runtime guide](interface.md), [key maps](interface.md#choose-the-controls)
and [document formats](interface.md#optional-json-and-yaml-layouts).
The [runbook reader](../demos/runbooks/README.md) belongs to the example host.

## Embedded editors

With the optional `editor` feature, mount `newtui::editor::Editor` inside
a Ratatui child rectangle. An `Edit` preset selects Emacs, Nano or Vi.
A host can replace or disable shortcuts, handle submission and choose
which instance receives a key, paste or click. A hidden field retains
its contents. A click outside the granted cells has no effect.

`just editor` exercises a live prompt and three independent fields.
Below 96 columns, the form uses the full width. F12 toggles it.
See the [embedding guide](interface.md#embed-one-editor-per-field),
[form renderer](../newtui-catalog/src/live/render/fields.rs) and
[editor contracts](../tests/editor.rs).

## Dialogs and scrollbars

[Walkthrough](../demos/README.md#try-the-review-dialog) · [Tape](../demos/dialog.tape) ·
[GIF](../demos/dialog.gif) · [Animated PNG](../demos/dialog.png)

Attach a `dialog` to a node in a [layout document](../demos/layouts/dialog.yaml)
or call `Node::with_dialog`. The [Newt Agent example](../newtui-catalog/examples/dialog/main.rs)
shows the same prompt as a screen overlay and inside an accordion.
Run `just dialog` and press F2 to switch between them. Drag the title to
move the prompt, the corner to resize, or the thumb to scroll. Click the
track to seek or an arrow to move one row or column. Drag the bottom
thumb to read long lines, or pan with Ctrl+H and Ctrl+L. F4 toggles
wrapping. F7 changes both bars and F8 recenters the dialog. Hosts enable
title dragging with `draggable: true`.

The [host guide](interface.md#open-a-dialog) covers focus, clipping and
typed results. A host can also use the scrollbar geometry on its own.
The same projection answers both paint and pointer queries.

```rust
use newtui::interface::scrollbar::{Axis, Part, Scrollbar, Symbols};
use newtui::layout::Rect;

let theme = Symbols { arrows: Some(('▲', '▼')), track: '▒', thumb: '▓' };
let gutter = Rect { x: 72, y: 3, width: 1, height: 12 };
let bar = Scrollbar::new(Axis::Vertical, gutter, 0, 6, theme).unwrap();
assert_eq!(bar.hit(72, 3), Some(Part::Backward));
assert_eq!(theme.glyph(bar.hit(72, 4).unwrap()), '▓');
assert_eq!(bar.seek(72, 13), 6);
assert!(Scrollbar::new(Axis::Vertical, gutter, 0, 0, theme).is_none());

let bottom = Rect { x: 2, y: 15, width: 70, height: 1 };
let horizontal = Symbols { arrows: Some(('◀', '▶')), ..theme };
let bar = Scrollbar::new(Axis::Horizontal, bottom, 0, 4, horizontal).unwrap();
assert_eq!(bar.hit(3, 15), Some(Part::Thumb));
assert_eq!(bar.drag_to(70, 16), 4);
```

## Diff data and text

`newtui::diff` is a data model and interchange surface, available without
default features. It holds file paths, metadata, hunks, and source lines supplied
by a host. It computes no changes and has no review state, terminal, or effects.
The [interchange contract](diff-model.md) describes the supported domain.

```rust
use newtui::diff::{from_unified, FileKind};

let patch = "--- /dev/null\n+++ b/example.py\n@@ -0,0 +1 @@\n+print('hello')\n";
let changes = from_unified(patch).unwrap();
assert_eq!(changes.files()[0].kind(), FileKind::Added);
assert_eq!(changes.files()[0].additions(), 1);
assert_eq!(changes.to_unified(), patch);
assert_eq!(changes.to_markdown(), format!("```diff\n{patch}```\n"));
```

No widget or interactive demo is claimed by this model-only entry; those are
the remaining #19 surfaces.

<!-- layout: bsp -->
## `bsp` — panel layout

<!-- demo: bsp = bsp -->
Demo: [tape](../demos/bsp.tape) · [GIF](../demos/bsp.gif) · [animated PNG](../demos/bsp.png)

Live catalog: [normal](widgets/generated/bsp.png) · [narrow](widgets/generated/bsp-narrow.png) · [rejected edit](widgets/generated/bsp-error.png) · [recording inputs](widgets/generated/BSP-CAPTURES.md)

A pure binary partition of host-owned pane IDs. The host supplies the area,
split direction, and finite ratio; the library derives rectangles and dividers
without storing cell sizes. Each split reserves one divider cell. NaN and
infinity are rejected unchanged; finite ratios clamp to 0.1 through 0.9.

```rust
use newtui::layout::{changed_panes, Direction, LayoutTree, Rect};

let mut layout = LayoutTree::single(10);
assert!(layout.split(10, 20, Direction::Horizontal, 0.8));
let area = Rect { x: 0, y: 0, width: 200, height: 24 };
let large = layout.rects(area);
let small = layout.rects(Rect { width: 100, ..area });
assert_eq!((large[0].1.width, large[1].1.width), (159, 40));
assert_eq!((small[0].1.width, small[1].1.width), (79, 20));
assert_eq!(layout.rects(area), large);
assert_eq!(changed_panes(&large, &small), vec![10, 20]);
assert!(layout.set_ratio_at(&layout.splits(area)[0].path, 0.5));
```

The [geometry contract](layout.md) defines half-open saturated coordinate edges,
zero-area pane/path preservation, ratio rounding, and precise changed-pane
projection. Nine tests and two exhaustive 350-state walks cover its bounded
domain, with executable negative controls. This is package F's geometry slice;
dashboard behavior and Gilamonster cockpit adoption remain later work.

Launch `just catalog --item bsp`. Enter focuses the preview; Tab chooses a
divider, up/down adjusts its ratio, `s` shrinks/restores, and `x` demonstrates a
rejected NaN edit. The host composes existing widget fixtures inside the returned
rectangles and shows complete geometry status outside tiny previews. No Python
layout binding is claimed by this Rust primitive.

<!-- layout: frame -->
## `frame` — vertical frame

<!-- demo: frame = live_session -->
Demo: [tape](../demos/live_session.tape) · [GIF](../demos/live_session.gif) · [animated PNG](../demos/live_session.png)

Launch `just catalog --item frame` and press Enter. F6 switches between a
banner that stays as a compact status line and one that scrolls out of view.
The same geometry holds a filter in the deployment console.

`Frame::project` fits the measured regions to a terminal rectangle. Give it
`Anchor::Flow(0)` at launch, `Anchor::Tail` while following work or
`Anchor::Body(row)` after mapping a retained logical position to its new
wrapped row. Keep that position in the host when a temporary resize clips it.
The projection supplies half-open source ranges and hit targets. A host may
apply BSP layout within any resulting region.

```rust
use newtui::layout::{frame::{Anchor, Editor, Frame}, Rect};
let layout = Frame {
    banner: 4,
    body: Some(80),
    accessory: 1,
    editor: Some(Editor { rows: 2, max_rows: 3, cursor: 1 }),
    ..Frame::default()
};
let area = Rect { width: 80, height: 24, ..Rect::default() };
let view = layout.project(area, Anchor::Tail);
assert!(view.compact);
assert_eq!(view.body.rows, 60..80);
assert_eq!(view.editor.area.y, 22);
```

<!-- layout: modal -->
## `modal` — modal height

<!-- demo: modal = modal -->
Demo: [tape](../demos/modal.tape) · [GIF](../demos/modal.gif) · [animated PNG](../demos/modal.png)

A pure height policy for a modal viewport. The host reports the height it
granted, which the screen may have clamped, and maps its keys or pointer to a
`SizeKey`. `apply` returns the next request, or `None` when nothing changed.
Grow and Shrink step one row from the granted height, so holding Grow at full
height banks nothing. `To(rows)` is a drag target. All three leave zoom. Zoom
requests `FILL`; a second zoom restores the granted height from before it. No
request is ever below `MIN_ROWS` (4: border, one row, hint, border).

```rust
use newtui::layout::{ModalSize, SizeKey, FILL, MIN_ROWS};

let mut size = ModalSize::new(8);
let screen = 12;
assert_eq!(size.apply(SizeKey::Grow, size.requested().min(screen)), Some(9));
assert_eq!(size.apply(SizeKey::Zoom, 9), Some(FILL));
assert_eq!(size.apply(SizeKey::Zoom, screen), Some(9));
assert_eq!(size.apply(SizeKey::To(1), 9), Some(MIN_ROWS));
assert_eq!(size.apply(SizeKey::Shrink, MIN_ROWS), None);
```

`tests/modal.rs` walks every reachable state with the explorer, on screens of
4 to 12 rows from starting requests of 1 to 14, under grow, shrink, zoom and
drags to 0, 1, 4 and 20 rows. No request falls below `MIN_ROWS`, and every
grow or shrink steps from the granted height and leaves zoom. Plain tests pin
the zoom round trip, drag flooring, and the no-op at the minimum. Each guard
has an executed mutation in `tests/mutations.rs`.

Launch `just catalog --item modal`. Enter focuses the preview; Shift-↑/↓ (or
`+`/`-`, which the recorded tape uses) steps the height and `z` zooms and
restores. The preview is the modal's screen, and
the requested and granted heights are shown inside the modal and below it. The
host has no pointer, so `To` is not reachable from the catalog. No Python
binding is claimed for this Rust primitive.

<!-- component: accordion -->
## `accordion` — live summaries

<!-- demo: accordion = accordion -->
[Tape](../demos/accordion.tape) · [GIF](../demos/accordion.gif) · [Animated PNG](../demos/accordion.png)

An `Accordion` coordinates several open bodies. Each occurrence has a stable
ID. Titles and host detail keys can repeat. Supply items in display order
and replace the snapshot with `refresh` as work starts, grows or finishes.
Duplicate IDs reject the entire update. Removal forgets the item's choices.
If the focused item disappears, a surviving successor takes focus, then a
predecessor. With no survivors, Tab selects the first new header.

```rust
use newtui::components::accordion::{Accordion, AccordionSpec, Item};
use newtui::{Component, Key};

let failure = Item::new("test", "Integration tests", "✗ 1 failed")
    .detail("report", 12);
let package = Item::new("pack", "Package artifacts", "◉ 4s")
    .detail("output", 20).active(true);
let mut jobs = Accordion::new(AccordionSpec::new(10, 3),
    [failure.clone(), package]).unwrap();
assert_eq!(jobs.window("pack"), Some(17..20));
jobs.handle(Key::BackTab);
jobs.handle(Key::Right);
jobs.handle(Key::Down);

jobs.refresh([failure,
    Item::new("pack", "Package artifacts", "✓ 8s").detail("output", 40),
    Item::new("deploy", "Deploy", "◉ 1s").detail("output", 4).active(true)
]).unwrap();
assert_eq!(jobs.selected_id(), Some("test"));
assert_eq!(jobs.window("test"), Some(1..4));
assert_eq!(jobs.window("pack"), Some(0..0));
jobs.handle(Key::End);
assert_eq!(jobs.selected_id(), Some("deploy"));
```

The default live policy opens a starting body at its tail and folds automatic
windows on completion. Right pins a body open even if already expanded.
Left keeps it shut across updates. Choose `OnFinish::Keep` to retain open
bodies or `OnFinish::FoldAll` to close even manually opened bodies. The
outer viewport tracks the last active occurrence in display order, falling
back to the last item. New activity never takes keyboard focus. Moving to
an older item pauses outer following. Scrolling away from a live tail pauses
that body's following and keeps the window open on completion. Replacing
the retained source discards the old scroll position. End targets the latest item and resumes following
without overriding a manual close.

Tab and Shift-Tab move between headers. Up, Down and page keys scroll the
selected body first, then move through the list at the boundary. Enter, Space
or `click(viewport_row)` toggles a header. Use `dispatch` for typed actions.
On an open `Item::child`, **i** enters the child and `Action::Child` routes
keys by occurrence ID. Escape returns to the header, then to the enclosing
component. The [deployment example](../examples/support/accordion.rs) uses
another Accordion for per-host results.

The host owns retention, wrapping, styles and effects. A row anchor is an
index into the current wrapped body. Report updated counts after rewrapping.
`window` returns a bounded range, empty when folded or empty, and `None`
for missing detail. `layout` projects [FoldList](#fold_list--frames-that-unfold-inside-a-window)
rows with one header per collapsed item. `output` asks the host only for
visible source rows. `draw` adds a Ratatui frame and palette with the
`ratatui` feature. [Exhaustive tests](../tests/accordion_explorer.rs) exercise
reorders, live transitions, manual choices and zero-height viewports.

Run `just catalog --item accordion --width 72 --animate` and press Enter to
explore. The [standalone demo](../demos/README.md#try-the-accordion) also supports mouse clicks.

### Mix authored text with activity

Use the height the frame assigned to the body. The percentage includes
the summary. A 20-row body at 40% allows seven detail rows per activity.
The outer list scrolls when several windows fill it.

```rust
use newtui::components::accordion::{Accordion, AccordionSpec, Item, Presentation};
use newtui::interface::Policy;
let policy = Policy::default();
let mut list = Accordion::new(AccordionSpec::new(20, policy.detail_rows(20)), []).unwrap();
list.refresh_entries([
    (Item::new("question", "User", "").detail("message", 8),
     Presentation::Authored { preview_rows: policy.preview_rows }),
    (Item::new("run", "Tests", "").detail("out", 24).active(true),
     Presentation::Activity),
]).unwrap();
assert_eq!(list.window("run"), Some(17..24));
let preview = list.entry_window("question").unwrap();
assert_eq!(preview.rows, 0..3);
let hint = preview.disclosure(20, 19, |_| 4).unwrap();
assert_eq!((hint.text_cells, hint.unread_rows), (16, 6));
```

The last preview row shares space with the disclosure. Measure your handle
in cells and clip the prefix at a grapheme boundary. The host retains the
whole original text. Zero preview rows requests the full scrollable entry.
For wide text use the row ranges with the host's own renderer. The built-in
widget output uses the single-column alphabet. After rewrapping, refresh
the counts and call `restore_row` with the occurrence, source and new row
of the retained position. Live tails keep following.

### Recursive Accordion

Press `c` on Accordion in the live catalog or run
`just catalog --item recursive_accordion`. The [host](../newtui-catalog/src/recursive_accordion/tree.rs)
gives each nested list its own viewport and sends Escape to the deepest
focused child first. Fold Deployment and reopen it to see the same form
draft, document tab and edits. Telemetry keeps updating independently.

[Controls](../demos/README.md#try-the-recursive-accordion) · [Tape](../demos/recursive_accordion.tape) · [GIF](../demos/recursive_accordion.gif) · [Animated PNG](../demos/recursive_accordion.png)

<!-- component: doc_tabs -->
## `doc_tabs` — document tabs

<!-- demo: doc_tabs = doc_tabs -->
[Tape](../demos/doc_tabs.tape) · [GIF](../demos/doc_tabs.gif) · [Animated PNG](../demos/doc_tabs.png)

Open a stable host ID and label for each document. Duplicate IDs activate
their existing tab. Tab and Shift-Tab cycle without reordering. Ctrl+E
toggles View/Edit on the focused tab. Ctrl+W closes a clean tab immediately.
For dirty tabs, show the footer on `CloseRequested`. Forward the next key
even when it has no binding. Enter discards, every other key keeps the tab.
Focus moves right after close, then left at the end. The last close leaves
an empty model. Escape outside a prompt dismisses the surface and preserves
all tabs. Drain `take_events()` after each transition.

```rust
use newtui::components::doc_tabs::{DocTabs, ExternalChange};
use newtui::{properties, Component, Explorer, Key, Named, Observation, PropertyOutcome};

let seed = || {
    let mut tabs = DocTabs::default();
    tabs.open("a", "Plan");
    tabs.open("b", "Draft");
    tabs.set_dirty("b", true);
    assert_eq!(tabs.external_change("b"), Some(ExternalChange::Conflict));
    tabs.take_events();
    tabs
};
let protect = Named::new("discard requires confirmation", |o: &Observation<'_>| {
    let Observation::Transition { from, key, to, .. } = o else {
        return PropertyOutcome::NotApplicable;
    };
    let draft = |v: &newtui::View| v.rows.iter().any(|r| r.label == "Draft");
    if draft(from) && !draft(to) && (*key != Key::Enter || !from.footer.starts_with("Discard")) {
        return PropertyOutcome::Violated("lost unsaved draft".into());
    }
    PropertyOutcome::Held
});
let report = Explorer::new([Key::Tab, Key::BackTab, Key::Ctrl('e'), Key::Ctrl('w'),
    Key::Enter, Key::Esc, Key::Other]).explore(seed, &[
        &properties::selection_is_always_in_range(),
        &properties::escape_always_leaves_something(),
        &protect,
    ]);
assert!(report.exhausted && report.is_clean(), "{report}");
```

[The exhaustive tests](../tests/doc_tabs.rs) check every edge for up to
three tabs and all dirty masks, including identical labels. On external
change reload clean documents and flag dirty ones as stale. The host owns
the text and resolves conflicts.

`newtui::doc_strip` projects titles into the single-column widget alphabet.
It reserves the active title prefix, `*` for unsaved, `!` for stale and
`V` or `E` for mode. When these cannot share one row it stacks the active
cells. Give the strip enough height to display them. With `ratatui`,
`newtui::render_doc_tabs` returns the remaining body rectangle.

Run `just catalog --item doc_tabs`, press Enter and then Ctrl+W.
The [Markdown adapter](../newtui-markdown/README.md) supplies optional bodies
and a separate runbook demo.

<!-- component: compound_picker -->
## `compound_picker` — confirm a selection across fields

<!-- demo: compound_picker = compound_picker -->
[Tape](../demos/compound_picker.tape) · [GIF](../demos/compound_picker.gif) · [Animated PNG](../demos/compound_picker.png)

Give the root an ordered tree of existing `PickerSpec` and `DialerSpec`
values. Nest another `CompoundSpec` to add an inline group. The parent
owns navigation, validation and the only decision. Fields can share an
ordered catalog while keeping independent queries, windows and drafts.

```rust
use newtui::{Component, Flow, Key};
use newtui::components::compound_picker::{
    Catalogs, CompoundPicker, CompoundResult, CompoundSpec, FieldSpec, Selections,
};
use newtui::components::dialer::DialerSpec;
use newtui::components::picker::{PickerCatalog, PickerChoice, PickerSpec};

let spec = CompoundSpec::new("pair", "Pair", vec![
    PickerSpec::new("lead", "Lead", "leads").into(),
    PickerSpec::new("helper", "Sidekick", "helpers").into(),
    FieldSpec::from(DialerSpec::new("effort", "Effort", "levels"))
        .visible_when("lead", "orion"),
]);
let choices = |rows: &[(&str, &str)]| {
    PickerCatalog::new(rows.iter().map(|&(id, label)| PickerChoice::new(id, label))).unwrap()
};
let catalogs = Catalogs::from([
    ("leads".into(), choices(&[("atlas", "Atlas"), ("orion", "Orion")])),
    ("helpers".into(), choices(&[("swift", "Swift"), ("finch", "Finch"), ("wren", "Wren")])),
    ("levels".into(), choices(&[("low", "Low"), ("mid", "Medium"), ("high", "High")])),
]);
let initial = Selections::from([
    ("lead".into(), "orion".into()),
    ("helper".into(), "swift".into()),
    ("effort".into(), "mid".into()),
]);
let mut form = CompoundPicker::new(spec, catalogs, initial).unwrap();
for key in [Key::Tab, Key::Down, Key::Tab, Key::Right] {
    assert_eq!(form.handle(key), Flow::Stay);
    assert_eq!(form.result(), None);
}
let preview = form.draft();
assert_eq!(preview["helper"], "finch");
assert_eq!(preview["effort"], "high");
assert_eq!(form.handle(Key::Enter), Flow::Close(true));
assert_eq!(form.result(), Some(&CompoundResult::Accepted(preview)));
```

Field IDs must be unique across the tree. Catalogs check choice IDs locally.
The constructor rejects unknown references and dependency cycles, including
a group gated by one of its descendants. `visible_when` and `enabled_when`
both exclude inactive subtrees from traversal, dependencies and results.
`source_by` replaces a fixed catalog name with a map from a driver's choice
IDs to catalog names. A missing case leaves the field unresolved. When a
source changes or `refresh` replaces a catalog, a lost or disabled ID needs
explicit reselection. The host can read `active_path`, `actions`, `draft`
and `problem` without inspecting the display.

Enter opens a group or confirms every active leaf. An incomplete draft
moves focus to the first problem in dependency order. An empty form cannot
apply. Esc collapses a menu, backs out one group or cancels at the root.
The host owns persistence and conflict handling after acceptance.

Run `just catalog --item compound_picker --width 88` and press Enter.
**Ctrl-G** switches between the [two definitions](../examples/support/compound.rs).
Use `plain_text(width, height)` for a terminal-free preview or pass
`output(width, height)` to `ratatui_lines` with the optional ratatui feature.

<!-- component: picker -->
## `picker` — search and preview a single choice

<!-- demo: picker = picker -->
[Tape](../demos/picker.tape) · [GIF](../demos/picker.gif) · [Animated PNG](../demos/picker.png)

[Try six color schemes and configurations](../demos/README.md#try-the-picker)

Give each field its own `PickerSpec` and resolve its `source` to a
`PickerCatalog`. Two fields can share the catalog by cloning it. Each keeps
its own draft, query and scroll position. IDs must be unique within a
catalog. Labels can repeat.

```rust
use newtui::{Component, Flow, Key};
use newtui::components::picker::{
    Picker, PickerCatalog, PickerChoice, PickerResult, PickerSpec,
};

let spec = PickerSpec::new("theme", "Theme", "themes");
let themes = PickerCatalog::new([
    PickerChoice::new("solar", "Solar"),
    PickerChoice::new("dusk", "Dusk"),
    PickerChoice::new("mist", "Mist"),
]).unwrap();
let mut field = Picker::new(spec, themes, Some("solar".into()), None);
let mut standalone = field.clone();
assert_eq!(standalone.handle(Key::Down), Flow::Stay);
assert_eq!(standalone.candidate_id(), Some("dusk"));
assert_eq!(standalone.handle(Key::Enter), Flow::Close(true));
assert_eq!(standalone.result(), Some(&PickerResult::Accepted("dusk".into())));

assert!(field.browse(Key::Down));
assert_eq!(field.candidate_id(), Some("dusk"));
assert!(!field.browse(Key::Enter));
assert_eq!(field.result(), None);
assert!(field.plain_text(36, 7).contains("Dusk"));
```

↑↓ stops at either end and skips disabled choices and group headings.
Type to search labels and additional terms, or use Backspace to erase one
character. Set `search` to a character limit or `None` to disable it.
`viewport` counts choices. The star marks the original value and the
cursor marks the preview. ←→ inspects a clipped label. Esc collapses the
menu, then cancels. An empty result blocks Enter. After `refresh`, a
missing or disabled candidate requires a fresh ↑↓ selection by ID.

Run `just catalog --item picker --width 88` and press Enter. The
[example host](../examples/support/picker.rs) uses Tab and Shift+Tab to
collapse one menu and open the next. It reads the candidate IDs for the
preview and handles Enter and Esc for both menus and a Density `Dialer`.
`picker_row` stacks summaries on narrow screens. Pass its cells to
`ratatui_lines` with the optional `ratatui` feature, or read each line's
`text()` without a terminal.

<!-- component: dialer -->
## `dialer` — step through ordered choices

<!-- demo: dialer = dialer -->
[Tape](../demos/dialer.tape) · [GIF](../demos/dialer.gif) · [Animated PNG](../demos/dialer.png)

Use a Dialer when a few ordered values fit on a single row. The field ID
identifies the instance. Resolve its source to an ordered catalog of unique
IDs. Dialer and Picker share the same immutable catalog, so cloning a catalog
lets two fields edit independent drafts.

```rust
use newtui::{Component, Flow, Key};
use newtui::components::dialer::{
    Dialer, DialerCatalog, DialerResult, DialerSpec, DialerStop,
};

let spec = DialerSpec::new("density", "Density", "spacing");
let spacing = DialerCatalog::new([
    DialerStop::new("compact", "Compact"),
    DialerStop::new("mid", "Comfortable"),
    DialerStop::new("wide", "Spacious"),
]).unwrap();
let mut field = Dialer::new(spec, spacing, Some("mid".into()), None);
assert!(field.plain_text(18).contains("2/3 Comfortable"));

let mut solo = field.clone();
assert_eq!(solo.handle(Key::Right), Flow::Stay);
assert_eq!(solo.handle(Key::Enter), Flow::Close(true));
assert_eq!(solo.result(), Some(&DialerResult::Accepted("wide".into())));

assert!(field.step(Key::Right));
assert_eq!(field.candidate_id(), Some("wide"));
assert!(!field.step(Key::Enter));
assert_eq!(field.result(), None);
field.discard();
assert_eq!(field.candidate_id(), Some("mid"));
```

←→ skips disabled stops and stays at each end. Set `digits` to enable
1–9 as displayed positions, counting disabled gaps. Neither shortcut submits.
An empty catalog, a disabled stop or an unknown ID leaves no valid draft.
`refresh` resolves by ID. If the draft disappears, Enter waits for a fresh
choice. Right starts at the first enabled stop and Left at the last.

In a form, use `set_focused` and route edits through `step`. The parent
handles traversal and decides when to apply or discard all drafts. Standalone
Esc restores the current value. For aligned meters, pass the widest caption
length to `line`. Set `ascii` for plain markers. Feed `output` to
`ratatui_lines` for styled cells or use `summary` for a host-owned cursor.

Run `just catalog --item dialer --width 72` and press Enter to adjust
[Density and Verbosity](../examples/support/dialer.rs). The
[recorded demo](../demos/README.md#try-the-dialer) also shows a synthetic
request with an Allow scope and an independent Deny action.

<!-- component: fold_list -->
## `fold_list` — frames that unfold inside a window

<!-- demo: fold_list = fold_list -->
Demo: [tape](../demos/fold_list.tape) · [GIF](../demos/fold_list.gif) · [animated PNG](../demos/fold_list.png)

The host supplies a body row count per item and three row budgets: the list's
height, an unfolded frame's window, and a folded frame's preview. The component
owns selection, folds, each window's offset and the list's own scroll position.
No title or body text enters it. `layout()` names every visible row in drawing
order, with a scrollbar cell beside each row of a window that does not show its
whole body, so unfolding long output never pushes the rest of the list away.

```rust
use newtui::components::fold_list::{BarCell, FoldLimits, FoldList, FoldRow, FoldState};
use newtui::{Component, Key};

let limits = FoldLimits { height: 12, window: 5, preview: 2 };
let mut list = FoldList::new([40, 3], limits);
assert_eq!(list.window(0), Some(0..2)); // Folded: a two-row preview.
list.handle(Key::Char(' '));
assert_eq!(list.state(0), Some(FoldState::Expanded));
assert_eq!(list.window(0), Some(0..5)); // Unfolded: five of forty rows.
list.handle(Key::Down); // Scrolls the window; the selection stays.
assert_eq!((list.selected(), list.window(0)), (Some(0), Some(1..6)));
assert_eq!(
    list.layout()[1],
    FoldRow::Body { item: 0, line: 1, bar: BarCell::Track }
);
list.handle(Key::Tab); // The way past a long frame.
assert_eq!(list.selected(), Some(1));
```

Up/Down, PageUp/PageDown, Home and End scroll an unfolded frame's window and
move to the neighbouring item once the window is at that end. Tab/BackTab move
between items without scrolling. Space or Enter folds and unfolds; Right
unfolds and Left folds. Esc cancels without a host effect. An item whose body
fits the preview is `Plain`: it shows every row and has nothing to fold.

A thumb touches an end of a track of three or more rows only when the content
is at that end. `scrollbar()` gives the same thumb for the whole list. Both
come from the public `thumb(total, window, offset)`.

`push_live` adds output that is still arriving and `set_rows` reports its
growth. A folded live item previews its newest rows under the hint; an unfolded
one follows its tail until the reader scrolls away, and then keeps their place.
`finish` ends the following; `set_rows` still re-counts a finished body, for a
host that wraps at a new width. `select`, `toggle` and `scroll` take an item index for
pointer hosts: a press on viewport row `n` belongs to the item in `layout()[n]`.

Launch `just catalog --item fold_list --width 88`. Enter focuses the preview;
`a` appends a row to the running command and `d` ends it, both as host actions.
The host draws `>` on the selected header, `+` folded and `-` unfolded. The
inner bar is the selected frame's window and the outer bar is the list. The
named demo uses the same component and fixture, with Left/Right for width, `f`
for fixtures and `r` for reset.

A one-row viewport shows headers only, and a zero-height one names no row.
Wrapping, wide characters, search, and opening a body in a separate pager are
host surfaces. No Python binding is claimed for this component.

<!-- component: linked_panes -->
## `linked_panes` — cursor-driven correspondence

<!-- demo: linked_panes = linked_panes -->
Demo: [tape](../demos/linked_panes.tape) · [GIF](../demos/linked_panes.gif) · [animated PNG](../demos/linked_panes.png)

The host supplies row counts, monotone numeric regions, viewport heights, and
source content. The component owns each cursor and window offset, focus, link
mode and a directional correspondence result. No text enters its `View`.
The [navigation contract](linked-panes.md) defines the numeric domain and the
distinction between a mapped source row and an insertion/deletion boundary.

```rust
use newtui::components::linked_panes::{Correspondence, LinkedPanes, PaneSide, Region};
use newtui::{Component, Key};

let map = Correspondence::new([3, 5], vec![Region { first: 0..3, second: 0..5 }]).unwrap();
let mut panes = LinkedPanes::new(map, [2, 2]);
panes.handle(Key::Down);
assert_eq!(panes.position(PaneSide::First).cursor, Some(1));
assert_eq!(panes.position(PaneSide::Second).cursor, Some(2));
panes.handle(Key::Tab); // Focus only: no lossy reverse remapping.
assert_eq!(panes.position(PaneSide::First).cursor, Some(1));
```

Launch `just catalog --item linked_panes --width 88`. Enter focuses the preview;
Up/Down, PageUp/PageDown, Home and End move the cursor. Tab/BackTab changes focus,
`l` cycles Locked/Proportional/Unlinked, and Esc cancels without a host effect.
F1 returns to browsing. Left/right resizes the host viewport. The named demo
uses the same component and fixture, with `f` for fixtures and `r` for reset.

The host draws real old/new ASCII lines in BSP rectangles: `>` marks the active
cursor, `.` the other stored cursor, and `=` an actual mapped row. The status
uses one-based rows and `@` for each window's first row. `anchor N` means the
boundary before row N; `anchor EOF` means after the last row. Neither anchor
is rendered as an `=` source row. Complete status remains outside tiny panes.
Unequal regions map the selected cursor and then keep each cursor visible;
their window tops need not correspond exactly. Independent wheel scrolling,
diff syntax styling, hunk review and host staging effects are later surfaces.

<!-- component: settings_panel -->
## `settings_panel`

<!-- demo: settings_panel = settings -->
Demo: [tape](../demos/settings.tape) · [GIF](../demos/settings.gif) · [animated PNG](../demos/settings.png)

A pure settings state machine with choice dials, bounded integer dials, a model
dial, and a door into the host's backend chooser.

The [host adoption guide](settings-host-adoption.md) explains current pending
edits, accepted intent snapshots, numeric bounds, and the measured Newt adapter.

The host supplies every setting key, label, current value, accepted choice and
numeric bound through `SettingsSeed`; `newtui` supplies no product vocabulary.
After an accepted close, `intent()` describes changed key/value pairs, an
optional model pick, and whether to open the backend chooser. The host owns all
writes, validation, receipts, network calls, and drawing.

It answers Up/Down by clamping selection, Left/Right by clamping adjustable
dials, Enter by returning an apply or open-backends intent, and Esc by closing
without an intent. A host that wants `q` to quit maps it to `Key::Esc` while
decoding input; printable characters carry no policy here. An unreachable
backend is represented by `Model::new(current, None)`: the active model remains
visible, is not adjustable, and explains why it cannot move.

Its acceptance set requires selection in range, Esc to close without applying,
only adjustable rows to move, and every moved dial value to belong to the
host-supplied vocabulary. Numeric exploration should use a small representative
bound whose states are `{release, min, min + 1, max - 1, max}`; production
bounds remain host data.

```rust
use newtui::components::settings_panel::{
    acceptance, Backend, Choice, Model, Setting, SettingsPanel, SettingsSeed,
};
use newtui::{Explorer, Key, Property};

let seed = SettingsSeed::new(
    vec![
        Setting::choice(
            "tenacity",
            "tenacity",
            "auto",
            vec![Choice::new("auto", "inherit"), Choice::new("steady", "persist")],
        ),
        Setting::number("rounds", "round limit", "auto", "auto", 1, 4),
    ],
    Model::new("qwen", Some(vec![Choice::new("qwen", "active")])),
    Backend::new(Some("sol")),
);
let properties = acceptance(&seed);
let refs: Vec<&dyn Property> = properties.iter().map(AsRef::as_ref).collect();
let report = Explorer::new(Key::navigation())
    .explore(|| SettingsPanel::new(seed.clone()), &refs);
assert!(report.is_clean(), "{report}");
```

The same component is available as plain Python objects; the host still owns
the vocabulary, rendering, persistence, and terminal decoding.

```python
import newtui

panel = newtui.settings_panel(
    settings=[
        newtui.Setting.choice(
            "tenacity",
            "tenacity",
            "auto",
            [
                newtui.Choice("auto", "inherit"),
                newtui.Choice("steady", "persist"),
            ],
        )
    ],
    backend="sol",
    models=["qwen", "nemotron"],
)
panel.handle(newtui.Key.RIGHT)
assert panel.view().rows[0].value == "steady"
```

Every widget builder returns renderer-neutral `WidgetOutput`: lines of text
runs carrying semantic tones. Widths are display columns. Labels and values
that do not fit are clipped, including at widths narrower than the label; zero
width or height returns the corresponding empty rectangle.

### The glyph alphabet

Labels and caller-formatted values use the same deliberately closed glyph
alphabet as chart data. Any character outside it is replaced with `?`: this is
lossy, but visible in production and still exactly one display column. Hosts
that need the original spelling retain it in their own data; widgets never
silently drop or mismeasure it.

A widget counts one column per codepoint, so the alphabet is the codepoints
that take exactly one: ASCII; Latin, Greek and Cyrillic letters; dashes,
quotation marks, bullets and the ellipsis; superscripts, currency signs and
letterlike symbols; arrows; mathematical and technical symbols; box drawing,
block elements and geometric shapes; ballot boxes and check marks; and
braille. Text that takes two columns or none stays outside: CJK, emoji,
combining marks, tabs and other controls. An accented letter is in the
alphabet as one codepoint (`é`, U+00E9) and not as a letter followed by a
combining mark.

```rust
use newtui::declared_glyph_or_replacement as glyph;

let shown: String = "café — 5 ≤ 7 → ✓ 日本 🦎".chars().map(glyph).collect();
assert_eq!(shown, "café — 5 ≤ 7 → ✓ ?? ?");
```

The table is `SINGLE_COLUMN` in `src/widget/output.rs`. The core has no
runtime dependency, so the table is written by hand, and `tests/alphabet.rs`
checks every codepoint in it against the `unicode-width` crate. A terminal
set to draw East Asian Ambiguous characters two columns wide misaligns many
of them, as it always did `·` and the block glyphs.

<!-- widget: sparkline -->
## `sparkline`

<!-- demo: sparkline = sparkline -->
Demo: [tape](../demos/sparkline.tape) · [GIF](../demos/sparkline.gif) · [animated PNG](../demos/sparkline.png)

A multi-row history graph over a caller-declared maximum. Empty and non-finite
samples render as empty signal; `SparkDirection` chooses the growing edge.

```rust
let graph = newtui::sparkline(&[10.0, 80.0], 100.0, 8, 3, newtui::SparkDirection::Up);
assert!(graph.validate(8, 3).is_ok());
```

<!-- widget: butterfly -->
## `butterfly`

<!-- demo: butterfly = butterfly -->
Demo: [tape](../demos/butterfly.tape) · [GIF](../demos/butterfly.gif) · [animated PNG](../demos/butterfly.png)

Two current values grow away from a stable centre marker. The host supplies
both labels and the shared maximum.

```rust
let net = newtui::butterfly(20.0, 60.0, 100.0, "TX", "RX", 16, 1);
assert!(net.validate(16, 1).is_ok());
```

<!-- widget: butterfly_history -->
## `butterfly_history`

<!-- demo: butterfly_history = butterfly_history -->
Demo: [tape](../demos/butterfly_history.tape) · [GIF](../demos/butterfly_history.gif) · [animated PNG](../demos/butterfly_history.png)

A long pair of independent history bars, mirrored around one stable center.
The host supplies oldest-first samples and one shared maximum. Newest samples
align at the bottom; an absent sample leaves its own side empty. The
[history contract](butterfly-history.md) defines alignment, clipping and
invalid-data behavior. It requires no feature flag or runtime dependency.

```rust
let wings = newtui::butterfly_history(&[20.0, 80.0], &[70.0, 10.0], 100.0, 41, 8);
assert!(wings.validate(41, 8).is_ok());
```

Launch `just catalog --item butterfly_history --width 88 --animate`. The
catalog and named demo feed the pure builder a deterministic synthetic stream
every 250 ms. TX and RX have independent cycles and numeric readouts; original
samples and the clock remain host data. Space pauses/resumes, `.` advances one
sample and stays paused, and `r` resets to tick zero. The compact `butterfly`
builder remains one row; its named demo composes that live meter above this
history so both can be compared at the same tick.

The same live mode drives sparkline, heat meter, gauge, bar, core grid and the
BSP host's numeric panes. Core grid uses twelve independently phased burst and
cooling histories, with each current value equal to its final sample. The
256-sample host window fills every supported catalog width. Normal catalog
launches remain still until `--animate`, Space, or a single step selects live
data; empty and invalid-data fixtures do not invent fresh samples.

<!-- widget: heat_meter -->
## `heat_meter`

<!-- demo: heat_meter = heat_meter -->
Demo: [tape](../demos/heat_meter.tape) · [GIF](../demos/heat_meter.gif) · [animated PNG](../demos/heat_meter.png)

A current percentage with optional labels around a positional heat ramp.

```rust
let disk = newtui::heat_meter("disk", 72.0, "72%", 16, 1);
assert!(disk.validate(16, 1).is_ok());
```

<!-- widget: gauge -->
## `gauge`

<!-- demo: gauge = gauge -->
Demo: [tape](../demos/gauge.tape) · [GIF](../demos/gauge.gif) · [animated PNG](../demos/gauge.png)

A current value against a maximum. Wide output shows the caption; narrow
output preserves the gauge signal and clips it to the rectangle.

```rust
let daily = newtui::gauge("daily", 7.5, 10.0, 20, 1);
assert!(daily.validate(20, 1).is_ok());
```

<!-- widget: bar -->
## `bar`

<!-- demo: bar = bar -->
Demo: [tape](../demos/bar.tape) · [GIF](../demos/bar.gif) · [animated PNG](../demos/bar.png)

A host-formatted value label beside a bar. Units remain host vocabulary.

```rust
let cpu = newtui::bar("cpu", 45.0, 100.0, "45%", 16, 1);
assert!(cpu.validate(16, 1).is_ok());
```

<!-- widget: core_grid -->
## `core_grid`

<!-- demo: core_grid = core_grid -->
Demo: [tape](../demos/core_grid.tape) · [GIF](../demos/core_grid.gif) · [animated PNG](../demos/core_grid.png)

One compact current-value and history row per visible core. Missing cores fill
their rows with blanks, so the result always occupies the requested height.

```rust
let cores = [newtui::CoreSeries {
    label: "0",
    current: 45.0,
    history: &[20.0, 45.0],
    maximum: 100.0,
}];
let grid = newtui::core_grid(&cores, 16, 4);
assert!(grid.validate(16, 4).is_ok());
```

<!-- widget: machine_card -->
## `machine_card`

<!-- demo: machine_card = machine_card -->
Demo: [tape](../demos/machine_card.tape) · [GIF](../demos/machine_card.gif) · [animated PNG](../demos/machine_card.png)

One computer's CPU, memory, GPU, network traffic and processes. From 60
columns by 12 rows it draws graphs in two columns. Below that, each reading
takes one row.

A missing reading shows `n/a`, and a measured zero shows `0`. Say where the GPU
keeps its data with `GpuMemory`: a `Separate` pool gets its own chart, and a
`Shared` one appears once, as the system pool. The card never guesses this from
the machine's name.

```rust
use newtui::{BusySeries, GpuMemory, MachineCard, MachineGpu, MemoryPool};

let card = newtui::machine_card(
    &MachineCard {
        name: "workstation",
        cpu: BusySeries { current: Some(45.0), history: &[20.0, 45.0] },
        memory: MemoryPool {
            used: Some(24.0),
            capacity: Some(128.0),
            history: &[16.0, 24.0],
            unit: "GB",
        },
        gpu: Some(MachineGpu { busy: BusySeries::default(), memory: GpuMemory::Shared }),
        ..MachineCard::default()
    },
    88,
    24,
);
assert!(card.validate(88, 24).is_ok());
```

<!-- widget: checklist -->
## `checklist`

<!-- demo: checklist = checklist -->
Demo: [tape](../demos/checklist.tape) · [GIF](../demos/checklist.gif) · [animated PNG](../demos/checklist.png)

A plan's steps under a one-row progress header. The host supplies a title,
the steps in order with a state each, and any labelled lines under a step,
such as the command that checks it. The widget numbers the steps, wraps each
one at spaces under its own text, and never truncates: a word longer than a
row is split. Other whitespace reads as a space.

```rust
use newtui::{checklist, checklist_height, ChecklistStep, StepState};

let steps = [
    ChecklistStep::new(StepState::Done, "Read the help module"),
    ChecklistStep::new(StepState::Active, "Roll up the long command list into one line")
        .detail("verify", "cargo test help"),
    ChecklistStep::new(StepState::Todo, "Open the pull request"),
];
let height = checklist_height(&steps, 32);
let plan = checklist("plan", &steps, 32, height);
assert!(plan.validate(32, height).is_ok());
let rows: Vec<String> = plan.lines.iter().map(|line| line.text()).collect();
assert_eq!(rows[0].trim_end(), "plan  \u{2588}\u{2592}\u{b7}  1/3");
assert_eq!(rows[2].trim_end(), "\u{2192} 2. Roll up the long command");
assert_eq!(rows[3].trim_end(), "     list into one line");
assert_eq!(rows[4].trim_end(), "     verify cargo test help");
```

`✓` marks a finished step, `→` the one in hand, `✗` a failed one and `·` one
not started. The header strip holds one cell per step in the same order. As
the width shrinks the header keeps its count longest, then the strip, then
the title.

`checklist_height` is the height that shows every row at a width. A smaller
height keeps the header and shows the rows from the step in hand on, falling
back to the first failed step and then the first one not started; the hidden
rows are counted in an `OmittedRows` notice. A height of one is the header
alone: a one-line progress summary.

Below sixteen columns of step text the numbers go and the marks stay
(`compact`). Below three columns only the marks fit (`marks`), one row per
step. Both are reported as a `LayoutFallback`. A detail's label is clipped
when it is wider than the text column. Characters outside the widget alphabet
become `?` and are counted in a `GlyphReplacements` notice.

Launch `just catalog --item checklist --width 88 --animate`. The catalog and
the named demo finish one step of a host-owned plan at each tick; the `error`
fixture stops a step and shows its result, and `long` needs two columns for
its numbers. The widget holds no state: which steps are done, what a detail
says, and whether a finished step still shows its command are host decisions.

<!-- widget: diff -->
## Diff

<!-- demo: diff = diff -->
Demo: [tape](../demos/diff.tape) · [GIF](../demos/diff.gif) · [animated PNG](../demos/diff.png)

One supplied change, three cell geometries: unified source lines, paired old/new
panes, and per-file statistics. Complete line numbers, context folding, binary
and metadata-only descriptions, and typed notices keep small viewports honest.
The [diff display contract](diff-widget.md) defines counters and fallback rules;
original source remains available through the [model and text face](diff-model.md).

```rust
let changes = newtui::diff::from_unified(
    "--- a/example\n+++ b/example\n@@ -1 +1 @@\n-old\n+new\n"
).unwrap();
let output = newtui::diff(newtui::DiffData::new(&changes), 40, 8);
assert!(output.validate(40, 8).is_ok());
let projection = newtui::diff_with_sources(newtui::DiffData::new(&changes), 40, 8);
assert_eq!(projection.output, output);
let addition = projection.sources.iter().find(|span| span.side == newtui::DiffSide::New).unwrap();
assert_eq!(addition.line_number, 1);
assert_eq!(addition.source_codepoints, 0..3);
let tiny = newtui::diff(newtui::DiffData::new(&changes), 0, 0);
assert!(!tiny.notices.is_empty());
```

## Python exploration cost

The Rust explorer can judge a component implemented in Python. It holds the
GIL throughout the walk: replay constructs a fresh Python component and every
`handle`, `view`, and optional `fingerprint` call returns to Python, so there is
no sound `allow_threads` boundary to take.

The reproducible benchmark in `newtui-py/benchmarks/gil_walk.py` explores a
real Python mixer with four five-position dials. A release build on CPython
3.12.3, x86-64, an Intel Core i7-11700B measured 2,500 states and 15,000
transitions in a median 0.313794 seconds across five walks: 20.920 microseconds
per transition. That number includes factory replay, Python callbacks, Rust
property checks, and report construction; it is the cost callers actually pay,
not an isolated crossing microbenchmark.

A Python callback exception becomes a structured `report.errors` entry with
the callback name and key path. The affected branch closes, `report.is_clean`
is false, `report.verdict` is `incomplete` with a reason, and no exception or
panic crosses the FFI boundary. Otherwise the verdict preserves the Rust
report's three answers — `clean`, `violated`, and `incomplete` — rather than
asking callers to infer completeness from `is_clean` and `exhausted`.

`report.properties` carries each supplied claim's observation, applicable,
and held counts with a derived `not_applicable`, `held`, or `violated` outcome.
This belongs to the in-memory Python explorer because it says whether the
acceptance claims were exercised at all. The views and a portable corpus do
not cross this face; those require #13's separately governed wire format.
