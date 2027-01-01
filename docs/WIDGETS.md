# Widget catalog

Choose a screen or a control, run it with local data, then open the
[API examples](CATALOG.md) to see what your application supplies.
From the repository root, `just catalog` opens the interactive gallery.
Press `/` to search, Enter to try a control and F1 to return.

| I want to… | Start here | Run it |
| --- | --- | --- |
| Keep input visible while jobs finish | [Session and deployment layouts](#declarative-screens) | `just catalog --item live_session` |
| Ask for a decision without losing the current view | [Dialogs and scrollbars](#dialogs-and-scrollbars) | `just dialog` |
| Edit several fields independently | [Embedded editors](#embedded-editors) | `just editor` |
| Search, step through options or confirm a form | [Pickers and dials](#pickers-and-dials) | `just catalog --item compound_picker` |
| Revisit long output while other work runs | [Accordion](#accordion) · [Folding output](#folding-output) | `just catalog --item accordion` |
| Read files and compare changes | [Document tabs](#document-tabs) · [Diff](#edited-files) · [Linked panes](#linked-pane-navigation) | `just catalog --item diff` |
| Arrange a workspace | [Panel geometry](#panel-geometry) | `just catalog --item bsp` |
| Track progress or changing values | [Plans](#plans) · [Graphs and meters](#featured-heat-graphs-and-meters) | `just catalog --item core_grid --animate` |

The [Rust crate](https://crates.io/crates/newtui) provides reusable controls,
layout and state. The catalog supplies example data, a renderer and terminal
input. [Additional sources](#more-widgets) and [planned widgets](#planned-workspace-widgets)
are listed separately.

## Declarative screens

The [session layout](../demos/layouts/session.yaml) gives history the body
of a frame and keeps a plan above the prompt. Type into the prompt while
two operations finish in a different order. Tab into history and scroll
back. The draft stays where you left it.

[![Reading earlier output while another operation finishes and a prompt stays visible](../demos/live_session.gif)](../demos/README.md#try-the-live-session-and-deployment-console)

| Try | What changes |
| --- | --- |
| `just catalog --layout demos/layouts/session-scroll.yaml` | The banner scrolls with history. Compare the [pinned layout](../demos/layouts/session.yaml). |
| `just catalog --layout demos/layouts/deployment.json` | Inspect a failing check while the other regions keep updating. [Watch the deployment](../demos/deployment.gif). |
| `just catalog --item live_session --bind next=j --bind previous=k` | Use `j` and `k` in history. The same letters still type into the prompt. |
| `just catalog --runbook demos/runbooks/session.md` | Read the [runbook](../demos/runbooks/session.md) and run its marked layout in the catalog. |

Build a screen with [`newtui::interface::Definition`](interface.md) and
`Bindings` in the default crate. Enable `layout-documents` to read YAML
or JSON. The host supplies the text, values, key maps and drawing code.
[Change a layout](../demos/README.md#change-a-layout) · [Remap actions](../demos/README.md#change-the-keys)

## Dialogs and scrollbars

Run `just dialog`. The [review layout](../demos/layouts/dialog.yaml)
pairs a Markdown question with a literal file preview. Drag the bottom
thumb to read the end of line 09. Press F2 to move the same prompt from
the screen into the accordion. Choose **Apply** to see `Completed(Apply)`
or press Esc to see `Closed(Dismissed)`. The example writes no files.

[![Dragging both scrollbars and moving the review dialog before choosing Apply](../demos/dialog.gif)](../demos/README.md#try-the-review-dialog)

Use [`newtui::interface::dialog::Dialog`](interface.md#open-a-dialog)
with a [typed or document-based layout](CATALOG.md#declarative-interfaces).
Set `draggable: true` for the title and `resizable: true` for the corner.
Enable either axis with [`Scrollbars`](CATALOG.md#dialogs-and-scrollbars).
The same cells drive painting and pointer input. F7 switches between
arrow buttons and an uninterrupted track. Both APIs work in the default
crate. [Try custom glyphs and keys](../demos/README.md#try-the-review-dialog).

## Pickers and dials

These controls live in `newtui::components` and need no optional features.
In the gallery press Enter to interact with a selection.

| Control | Choose it when | Run it |
| --- | --- | --- |
| [`picker::Picker`](CATALOG.md#picker--search-and-preview-a-single-choice) | A list needs search, groups or a live preview. [Watch](../demos/picker.gif) | `just catalog --item picker` |
| [`dialer::Dialer`](CATALOG.md#dialer--step-through-ordered-choices) | A short ordered set fits on one line. [Watch](../demos/dialer.gif) | `just catalog --item dialer` |
| [`compound_picker::CompoundPicker`](CATALOG.md#compound_picker--confirm-a-selection-across-fields) | A change in one field affects the next choice and the form needs a single confirmation. | `just catalog --item compound_picker` |
| [`settings_panel`](CATALOG.md#settings_panel) | Users need to adjust settings and apply or cancel them together. [Watch](../demos/settings.gif) | `just catalog --item settings_panel` |

[![Changing dependent deployment fields and confirming a compound choice](../demos/compound_picker.gif)](../demos/README.md#try-the-compoundpicker)

## Embedded editors

Enable `editor` for [`newtui::editor::Editor`](CATALOG.md#embedded-editors).
Run `just editor`. The deployment draft puts an Emacs environment field,
a Nano rollout label and a multiline Vi note beside a live session. Each
field retains its own cursor, text, selection and undo history.

[![Changing a deployment draft with clicks, Tab and a Vi selection](../demos/editor.gif)](../demos/README.md#try-the-embedded-editors)

[Try the walkthrough](../demos/README.md#try-the-embedded-editors) or
[embed an editor](interface.md#embed-one-editor-per-field).

## Accordion

[`newtui::components::accordion::Accordion`](../src/components/accordion/mod.rs)
keeps a separate reading position for each job. Live work can open and fold
automatically while the reader keeps a failure open. The component and row
projection have no dependencies. Enable `ratatui` for `Accordion::draw`.

![Reading a failure while packaging finishes and opening nested host results](../demos/accordion.gif)

Run `just catalog --item accordion --width 72 --animate`, press Enter and
scroll. Press **d** for a deployment and **i** to enter the per-host results.
See the [example and controls](../demos/README.md#try-the-accordion).

## Document tabs

| Shipped widget | Import | Features |
|---|---|---|
| Document tabs | [`newtui::components::doc_tabs::DocTabs`](../src/components/doc_tabs.rs) and `newtui::doc_strip` | None. Enable `ratatui` for `newtui::render_doc_tabs`. |

The [runbook demo](../demos/README.md#try-document-tabs) uses the separate
[`newtui-markdown` member](../newtui-markdown/README.md) for View and Edit.
The core keeps its empty default dependency tree. Try the metadata alone
with `just catalog --item doc_tabs`. Press Enter, then Ctrl+W to see the
discard prompt. [Run the Explorer example](CATALOG.md#doc_tabs--document-tabs)
to check what happens on Escape and unmapped keys.

![A runbook reloading and an unsaved edit surviving an external change](../demos/doc_tabs.gif)

## Edited files

The [diff widget](diff-widget.md) presents unified hunks, split old/new panes,
and file statistics from the same supplied change. It includes source line
numbers, context folding and exact notices when content cannot fit. Original
text remains available in the [model's Markdown face](diff-model.md).
Open the `diff` entry in the live catalog to try geometry, folding and scrolling.

![Live catalog showing old and new source side by side](widgets/generated/diff-split.png)

Launch `cargo run -p newtui-catalog -- --item diff --width 88`. The same
recording also shows [unified hunks](widgets/generated/diff-unified.png),
[file statistics](widgets/generated/diff-stat.png),
[Unicode and overflow notices](widgets/generated/diff-unicode.png), and
[a one-column preview with complete notices outside it](widgets/generated/diff-tiny.png).
The [animated walkthrough](../demos/catalog/diff.gif) and
[recording inputs](widgets/generated/CAPTURES.md) come from this running host.

## Panel geometry

The [BSP layout primitive](layout.md) places panes using stored ratios, so an
80/20 split returns to the same rectangles after shrinking and restoring the
terminal. Hosts receive divider paths and the IDs of panes whose geometry
changed. Pane content and navigation remain host responsibilities.

![Real widgets inside the live catalog's BSP panel layout](widgets/generated/bsp.png)

Launch `just catalog --item bsp --width 88` to change ratios, select a divider,
and try shrink/restore. [Narrow geometry](widgets/generated/bsp-narrow.png),
[rejected nonfinite edits](widgets/generated/bsp-error.png), and the
[recorded interaction](../demos/catalog/bsp.gif) use the same host.
[Recording inputs](widgets/generated/BSP-CAPTURES.md) accompany the images.
The crate provides the geometry. The host supplies pane content and handles divider input.

The [modal height policy](layout.md#modal-height) decides how tall a modal
asks to be under grow, shrink, zoom and drag, stepping from the height the
host actually granted. Launch `just catalog --item modal` and use Shift-↑/↓
and `z`; the [named demo](../demos/modal.gif) records the same keys.

## Linked pane navigation

The [linked pane component](linked-panes.md) coordinates cursors and scrolling
across host-supplied correspondence. Switch between region linking,
proportional linking, and independent navigation without moving the cursor
merely by changing focus. Empty counterparts remain explicit anchors.

![Linked source panes in the live catalog](widgets/generated/linked-panes.png)

Launch `just catalog --item linked_panes --width 88`. Enter focuses the preview,
Tab changes sides, arrows and page keys move, and `l` changes the linking mode.
The [missing-counterpart capture](widgets/generated/linked-panes-anchor.png)
shows an anchor without highlighting an unrelated source line.
The [recorded demo](../demos/linked_panes.gif) uses the actual component and
host-owned source; the [capture inputs](widgets/generated/LINKED-PANES-CAPTURES.md)
make the screenshots reproducible. Diff-specific review and document browser
composition remain later slices.

## Folding output

The [fold list](CATALOG.md#fold_list--frames-that-unfold-inside-a-window)
unfolds long output in place. An unfolded frame shows a bounded window with
its own scrollbar, and the list keeps the selected frame inside the viewport,
so nothing is pushed off screen. Live output follows its tail until you scroll
away.

![Tool output frames folding and scrolling inside their windows](../demos/fold_list.gif)

Launch `just catalog --item fold_list --width 88`. Enter focuses the preview,
Space folds and unfolds, arrows and page keys scroll the window and then move
on, and Tab jumps between frames. The recording uses the actual component and
host-owned text; its [capture inputs](../demos/captures/fold_list.md) make it
reproducible.

## Plans

The [checklist](CATALOG.md#checklist) shows a plan as numbered steps under a
one-row progress header. A long step wraps under its own text, the command
that checks it sits beneath it, and a view too short for the whole plan keeps
the header and the step in hand.

![A plan's steps finishing one at a time, then a narrow view and a failed step](../demos/checklist.gif)

Launch `just catalog --item checklist --width 88 --animate`. Space pauses,
`.` finishes one step and `r` starts the plan over. The recording uses the
actual builder and a host-owned plan; its
[capture inputs](../demos/captures/checklist.md) make it reproducible.

## Featured heat graphs and meters

Compact, colored charts built around the `░▒█` glyphs.

![Current transmit and receive rates above their flowing butterfly history](../demos/butterfly.gif)

The [butterfly history](butterfly-history.md) builds changing wings around a
shared center, while the compact meter shows the latest pair of readings.
The [core demo](../demos/core_grid.gif) shows twelve independent histories with
bursts, cooling periods, and matching current percentages. Sparkline, heat meter,
gauge, and bar demos also lead with changing data; resizing is a secondary check.

Launch `just catalog --item core_grid --animate` or
`just catalog --item butterfly_history --animate` to explore the synthetic
streams. Enter focuses the preview; Space pauses/resumes, `.` steps one sample,
and `r` resets. Real sampling and clocks remain in the host application.

This is the running catalog, drawing newtui's own builders with reproducible
host data. Launch `just catalog` from the repository, select a piece, and try
its normal, narrow, empty, invalid-data or long-content scenario. Enter moves
into the preview; the catalog's help shows how to return to browsing.

Capture it with `just catalog-capture`. The [recording inputs](widgets/generated/CAPTURES.md)
fix the fixtures, palette, font and viewport. [Light palette](widgets/generated/catalog-light.png)
and [narrow terminal](widgets/generated/catalog-narrow.png) captures come from
the same render path. The [animated walkthrough](../demos/catalog/catalog.gif)
shows the meter family; individual behavior demos remain in the catalogue.
The [unavailable backend](widgets/generated/catalog-error.png) fixture keeps
the active model visible and explains why its dial cannot move.

| Widget | What makes it useful | Library source |
|---|---|---|
| Heat graph | Rolling history across several rows, with color indicating each sample's intensity | [`sparkline`](../src/widget/sparkline.rs) |
| Mirrored history | Normal and inverted graphs compose into opposing histories for two related series | [`SparkDirection`](../src/widget/sparkline.rs) |
| Butterfly history | Scrolling sample pairs form independent wings around a stable center, using shared scaling | [`butterfly_history`](../src/widget/butterfly_history.rs) |
| Heat meter | A single row with a positional color gradient, a label, and a value | [`heat_meter`](../src/widget/heat_meter.rs) |
| Labeled bar | A compact amount or percentage with units or a custom value label | [`bar`](../src/widget/bar.rs) |
| Per-core history | One compact history and current value per core; generalize to any named series | [`core_grid`](../src/widget/core_grid.rs) |

## Machine cards

A machine card composes those graphs and meters. Its layout should describe
the hardware, rather than name the computer it was first drawn on.

| Variant | Shows | Library source |
|---|---|---|
| Machine card | CPU, cores, system memory, network activity and processes | [`machine_card`](../src/widget/machine_card.rs) |
| GPU machine card, separate memory | The same, with GPU activity and the GPU's own memory | [`GpuMemory::Separate`](../src/widget/machine_card.rs) |
| GPU machine card, unified memory | CPU and GPU activity around one shared memory pool | [`GpuMemory::Shared`](../src/widget/machine_card.rs) |

Storage is not part of the card yet. The [original implementation](../widget-sources/metrics.rs)
shows how it looked there.

A **DGX preset** can select the capabilities and memory layout appropriate to
that machine. It is a preset of the GPU card, not a separate widget family.
Unified memory must show the shared pool once; show CPU/GPU attribution only
when the supplied measurements support it.

The host supplies identity, capabilities, metrics, histories, and memory pools.
See the [machine-card extraction design](PLAN.md#machine-cards-describe-capabilities).

## More widgets

The [implementation sources](../widget-sources/README.md) include examples
from full applications. Use the crate APIs linked below for the butterfly,
gauge and scrollbar. The remaining rows link to example source code.

| Widget | Use it for | Source |
|---|---|---|
| Butterfly meter | Two rate bars around a center divider, with shared scaling and rate labels | [`butterfly`](../src/widget/butterfly.rs) |
| Activity heat row | Compress a history of counts into a row of density glyphs | [`build_heatrow_commits`](../widget-sources/swarm.rs) |
| Status history | Scan pass, fail, running, and cancelled results as colored cells | [`build_heatrow_status`](../widget-sources/swarm.rs) |
| Budget gauge | Compare spending or consumption against a limit | [`gauge`](../src/widget/gauge.rs) |
| Animated character | Give a harness an expressive ASCII companion with activity states and reaction text | [`character::draw`](../widget-sources/character.rs) |
| Resource table | Scroll through measured entities with sorting, filters, and formatted columns | [Process and pod tables](../widget-sources/machine_tab.rs) |
| Adaptive metrics list | Fit multiple entities using expanded graphs or compact meter rows | [`summary_layout`](../widget-sources/metrics.rs) |
| Scrollbar | Paint a vertical or horizontal track and route clicks and drags through the same geometry | [`interface::scrollbar::Scrollbar`](CATALOG.md#dialogs-and-scrollbars) |

## Controls from Newt

The [Newt TUI refactor][newt] supplies another set of donor components.
The generic settings component is available in newtui; the remaining controls
below are donors for future extraction.

| Donor component | Use it for | Source |
|---|---|---|
| Settings panel (extracted) | Navigate rows, step bounded values, apply or cancel | [`settings_panel.rs`][settings] |
| Backend chooser | Select and configure a provider or connection | [`backend_panel.rs`][backend] |
| Configuration editor | Edit host-supplied values while the host performs writes | [`config_panel.rs`][config] |
| Transcript pager | Navigate messages and fold long output | [`transcript_pager.rs`][pager] |
| Tab strip | Lay out and select open sessions | [`tab_bar.rs`][tabs] |

The [extraction plan](PLAN.md#package-a--move-settings_panel-across-first-blocks-c-e)
starts with settings. The included [settings-list implementation](../widget-sources/settings.rs)
also has text fields, checkboxes, option cycling, and scrolling.

## Optional workspace packages

The [Markdown adapter](../newtui-markdown/README.md) renders runbooks.
The separate [Mermaid package](mermaid.md) handles diagrams and reports
overflow. It requires Rust 1.95. The [Python bindings](../examples/python/README.md)
are built from this checkout. See the [testing model](testing-model.md)
for how to exercise a control without opening a terminal.

## Planned workspace widgets

| Widget | Use it for | Plan |
|---|---|---|
| Split panes | Proportional cockpit layouts with host-driven divider resizing | [F](PLAN.md#package-f--the-dashboard-layer-needs-b) |
| Linked diff review | Compose the linked navigation component with file/hunk addressing and diff actions | [J](PLAN.md#package-j--the-linked-two-pane-needs-f) |
| Tree | Browse files, outlines, or nested data without losing the cursor | [K](PLAN.md#package-k--the-tree-needs-a) |
| Changeset review | Select files and hunks; request stage, unstage, discard, or commit | [M](PLAN.md#package-m--the-changeset-review-surface-needs-j-k) |

[Proportional geometry](#panel-geometry) is available today. The planned
workspace adds application-level pane controls.

## As widgets land

Each entry gets an availability label, a preview from the library implementation,
a runnable example, its import and feature requirements, and an API link.
[Recorded demos](../demos/README.md) should show navigation and apply/cancel for
controls, and ordinary data plus a narrow viewport for charts.

The library calls interactive widgets **components** (`handle` + `view`).
Display widgets turn data into styled cells. Your harness supplies the data,
draws the result, and carries out requested actions.

[← README](../README.md) · [Development plan](PLAN.md)

[newt]: https://github.com/Gilamonster-Foundation/newt-agent
[settings]: https://github.com/Gilamonster-Foundation/newt-agent/blob/main/newt-tui/src/settings_panel.rs
[backend]: https://github.com/Gilamonster-Foundation/newt-agent/blob/main/newt-tui/src/backend_panel.rs
[config]: https://github.com/Gilamonster-Foundation/newt-agent/blob/main/newt-tui/src/config_panel.rs
[pager]: https://github.com/Gilamonster-Foundation/newt-agent/blob/main/newt-tui/src/transcript_pager.rs
[tabs]: https://github.com/Gilamonster-Foundation/newt-agent/blob/main/newt-tui/src/tab_bar.rs
