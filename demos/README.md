# demos

One recorded terminal demo per component, widget, or layout primitive, and the tapes that produce them.

## Why tapes and not screen recordings

A GIF made by pointing a recorder at someone's terminal is a screenshot of one
session: it drifts from the code silently, and nobody can tell whether it still
shows what the component does. A **tape** is a script — the keys, the timing,
the terminal size — so the GIF is a build artifact regenerated from the current
code, and a component whose demo no longer matches is a diff, not a vibe.

That is the same reason the acceptance corpus is data rather than prose.

```
just demos          # regenerate every GIF and APNG from its tape
just demo settings  # both formats for just one
```

Recorded with [VHS](https://github.com/charmbracelet/vhs).

Both commands build the named host once and pass Cargo's reported executable
to VHS, including with `CARGO_TARGET_DIR` or paths containing spaces. Set
`VHS_BIN=/path/to/vhs` to choose a recorder. They record into a fresh temporary
directory, require multiple frames, derive each APNG from its GIF, and decode
all outputs before replacing any existing captures. A missing frame set,
failed conversion or unreadable output leaves the previous set intact.
Per-piece inputs are retained under [`captures/`](captures/); regenerating one
demo leaves the other demos and their input records untouched.

## Live catalog

`just catalog` opens the interactive gallery. `just catalog-capture`
builds that host and records the checked-in `catalog/*.tape` sequences. The
capture script honors `CARGO_TARGET_DIR`; VHS receives Cargo's actual executable
path. The recording commands need `vhs`, `ttyd`, `ffmpeg`, `ffprobe` and a Chromium-compatible browser (VHS
locates or downloads the browser).

The current captures use VHS 0.11.0. Set `VHS_BIN=/path/to/vhs` to select a
recorder explicitly. VHS 0.12.0 can exit successfully without producing output;
the capture script checks fresh staged files and preserves previous captures
if recording fails. The tapes wait for the live catalog before taking a frame.

The catalog recordings show ordinary chart data, the one-line meter family,
a narrow viewport, an unavailable backend and a light palette. Still PNGs live in
`docs/widgets/generated/`; `catalog/catalog.gif` and `catalog/catalog.png`
are the animated walkthrough. Those overview captures supplement the
per-piece behavior demos below. They never substitute for exercising apply,
cancel, overflow and empty input.

The tapes pin the fixture, palette, font, pixel viewport and key sequence, and
disable cursor blinking. Inspect every generated frame before replacing a
documentation image; an empty border is not evidence that a widget rendered.

## Try the review dialog

Run the [review example](../newtui-catalog/examples/dialog/main.rs) from
the checkout. It uses a local draft and a simulated runbook change.

```sh
just dialog
just dialog --scrollbar '^v<>|#' --bind pan-left=a --bind pan-right=d
```

Without `just`, use `cargo run --locked -p newtui-catalog --example dialog`.

1. Start near 100 columns wide. Drag the gold thumb below the preview to
   the right to read the end of line 09. The bottom bar disappears when
   the text fits or F4 enables wrapping.
2. Drag the right thumb down to the recovery steps. Each arrow moves one
   row or column. Click the track to jump. Ctrl+H and Ctrl+L pan without a
   mouse. F7 changes the theme in place.
3. Move the title bar, resize from the lower right corner and press F8
   to recenter. F2 switches between the screen and the accordion. F3
   toggles modality. In non-modal mode, click the draft and use F6 to
   return to the prompt.
4. Choose **Apply** or press Esc. The host displays `Completed(Apply)` or
   `Closed(Dismissed)` and leaves the file unchanged. F5 opens a new
   review. Ctrl+C quits.

The [dialog YAML](layouts/dialog.yaml) declares the responses, placement,
text flow and size limits. The [host supplies the symbols and key map](../newtui-catalog/examples/dialog/controls.rs).
Use `--scrollbar '.@'` for a track and thumb without arrow buttons.

[GIF](dialog.gif) · [Animated PNG](dialog.png) · [Tape](dialog.tape) ·
[Recording inputs](captures/dialog.md) · [Builder guide](../docs/interface.md#open-a-dialog)

Regenerate this recording with `just demo dialog`.

## Try the Accordion

```sh
cargo run --example demo --features ratatui -- accordion
```

[Watch the recording](accordion.gif) or regenerate it with `just demo accordion`.
Scroll down inside Integration tests. Watch Package artifacts finish at
eight seconds and Smoke tests open while the failure stays in place.
Press End to resume following. All work is simulated in memory.

| Key | Action |
|---|---|
| Tab / Shift-Tab | Move to the next or previous header |
| Enter, Space or header click | Toggle details |
| Right / Left | Pin open or keep closed |
| Arrows up/down and page keys | Scroll the body, then move between jobs |
| End or e | Follow the latest activity |
| d | Switch between CI and deployment |
| i, then Tab and Enter | Enter Canary hosts and inspect the next host |
| Esc | Return to the header or exit the outer list |
| p / . / r | Pause or resume, advance one second, replay |
| n / q | Toggle a narrow list or quit |

## Try the live session and deployment console

```sh
just catalog --item live_session
just catalog --item deployment --theme light
just catalog --layout demos/layouts/session.yaml
just catalog --layout demos/layouts/session-scroll.yaml --ascii --theme light
```

[Read and run these layouts in Markdown](runbooks/README.md). The catalog
can explicitly load a marked YAML block, annotated sections or a small
Mermaid diagram and its bindings with `--runbook`.

The offline tour alternates between a [session](live_session.gif) and a
[deployment](deployment.gif). In the catalog, search for `live session`,
press Enter, then `l` on Accordion. All prompts and activity stay in memory.
The first submission starts a scripted build comparison. Later submissions
add text to history. No models, tools or hosts are contacted.

Watch startup line 6 as a second job finishes first. On a wide screen the
tour briefly shows the active bindings and policies beside a narrower session. The draft cursor
stays before “release”. In the second scene, open Amsterdam and inspect
the checkout failure while Virginia continues reporting health checks.

| Key | Action |
|---|---|
| F2 | Switch scenes and keep each draft or filter |
| F3 / F9 | Change the palette or switch to ASCII |
| F4 / F5 | Restart the tour or pause and resume the clock |
| F6 / F7 / F8 | Switch banner policy, cycle the spill limit or show all prompt text |
| F10 / F11 | Show keys and layout, or toggle a 44-column preview |
| Tab / Shift+Tab | Move between entries, input and the independent plan |
| Up / Down / Page Up / Page Down | Scroll detail, then move through history |
| Enter / Right / Left | Toggle, pin open or fold a history entry |
| Home / End | Revisit the top or follow the latest activity in history |
| i / Esc | Enter an open results table or return one level |
| Ctrl+U / Enter | Clear the editor or submit the prompt or filter |
| F1 / Ctrl+C | Return to the catalog or exit |

Editing or navigating takes over from the tour. Work keeps running unless
paused. A completed plan folds above the editor. Select it with Shift+Tab
and press `d` to dismiss it. F4 resets the demonstration.

In the live scenes, click an entry or plan header to fold it. Use the
wheel over a list, click a deployment check to inspect it, or click in the
prompt to place the cursor. The commands across the top and the form's
buttons also respond to clicks. Returning to the catalog releases the mouse.

### Try the embedded editors

Run **`just editor`** from the repository root. With Cargo alone, use
`cargo run --locked -p newtui-catalog -- --item editor --editor vi --bind fields=F12`.

[![Editing an environment, rollout label and operator note while builds run](editor.gif)](editor.png)

To replay the [recording](editor.tape), run `just demo editor` on Linux
with VHS, FFmpeg and the util-linux `script` command. The recording feeds
SGR mouse reports and keystrokes into a real 134 × 30 terminal.
The interactive demo needs none of those recording tools.

1. Replace `eu-west` with `eu-east` in the Emacs field. Ctrl+U clears it.
2. Click after `canary` and type `-blue` in the Nano field.
3. Tab to the Vi note. Press Esc, type `gg0vlllll` to select “Verify”,
   then type `cRun`. Click **check**. The draft stays local.
4. Click **Session ready** to inspect startup, then click in a field
   to resume editing. Ctrl+C quits.

Try another preset or change a shortcut with the catalog launcher.

```sh
just catalog --item editor --editor vi --bind fields=F12
just catalog --item live_session --editor nano
just catalog --item deployment --editor emacs
```

The first command opens a local deployment draft beside the live session.
Below 96 columns it uses the full viewport. Tab and Shift+Tab visit fields.
Each editor retains its own text and cursor. Alt+M cycles the selected
preset. F12 returns to the running scene and restores the form on the next
press. The default form key is Alt+E. Enter checks the draft locally.

Try the Vi note. Press Esc, type `gg0dw`, then `u` to undo. Use `v` with
a motion and `y` to copy. `:w` requests acceptance and `:wq` asks before
leaving. Both modeless editors accept Ctrl+O for a new line in the note.
The one-line fields flatten multiline pastes. The host reserves Ctrl+U to
clear a field and Ctrl+C to quit. Use `--bind` to change the host controls.

The same `--editor` choice applies to the session prompt and deployment
filter. The three example fields start with distinct presets to show that
an enclosing application can choose per instance.
See [Embed one editor per field](../docs/interface.md#embed-one-editor-per-field)
for the Rust API.

### Change the keys

```sh
just catalog --item live_session --bind next=j --bind previous=k --bind toggle=o --bind back=q --bind help=F12 --bind pause=Ctrl+p
```

Press F12 to see your shortcuts. Type `jkqo` into a draft. Press Tab
to inspect history, use `k` and `j` to move, `o` to fold and `q` to return.
The draft still contains those four letters. The same overrides apply to
`--layout` and to both scenes, including after a replay.

Each `--bind action=key` replaces all aliases. Use `next=j,Tab` for two
keys or `theme=none` to disable one action. Swaps work in either order.
Conflicting assignments in the same context fail before the terminal opens.
Use letters, named keys such as `Space`, `Plus`, `Comma`, `PageUp` or
`F1` through `F24` and modifiers such as `Ctrl+`, `Alt+` and `Shift+`.
A terminal may send the same code for two shortcuts, such as Tab and Ctrl+I.

| Scope | Actions |
|---|---|
| Both scenes | `catalog`, `quit`, `switch`, `fields`, `mode`, `theme`, `replay`, `pause`, `banner`, `spill`, `preview`, `ascii`, `help`, `width` |
| History and plan | `next`, `previous`, `up`, `down`, `page-up`, `page-down`, `first`, `follow`, `toggle`, `open`, `close`, `inspect`, `dismiss`, `back` |
| Prompt and filter | `history`, `plan`, `submit`, `escape`, `newline`, `clear`, `left`, `right`, `start`, `end`, `backspace`, `delete` |

See [Choose the controls](../docs/interface.md#choose-the-controls) to
bind actions in a Rust application.

### Change a layout

The catalog accepts [session YAML](layouts/session.yaml), [session JSON](layouts/session.json),
[deployment YAML](layouts/deployment.yaml) and [deployment JSON](layouts/deployment.json).
Edit a copy and pass its path with `--layout`. Set `pin` on the banner
to `scroll`. On the history node, set `window_percent` to 25 and
`preview_rows` to 1. Zero preview rows means show all. The spill budget
includes the header. Remove the `above_input` node to omit the plan.
The [version 1 tree](../docs/interface.md#optional-json-and-yaml-layouts)
replaces the original flat demo format. Each source uses its own editor.
`events` binds to `draft` and `hosts` binds to `filter`.

The equivalent typed entry point is

```rust
use newtui_catalog::{live::Definition, options::Options, Catalog};

let catalog = Catalog::new(Options {
    live: Some(Definition::session()),
    ..Options::default()
});
```

Use `Definition::deployment()` to start with the other scene. The catalog
supplies the status bar, text wrapping, editor and results table. History
and plan each use a separate [Accordion](#try-the-accordion). The example
accepts a fixed set of bindings and policies. There is no command language.

### Replay and verify

The [short ASCII tour](live_session_scroll.gif) uses the same clock and
events as the dark session. Its [layout](layouts/session-scroll.yaml)
changes just the banner pin. Recreate the animations locally with
`just demo live_session`, `just demo live_session_scroll` and
`just demo deployment`. Each recording includes the real terminal surface.
The session shows the last startup line immediately before readiness and a
single summary immediately after it.

At 4 ticks a second, pause with F5 around the following points.

| Time | What to check |
| --- | --- |
| 6 s | The last line is visible and typing is disabled. One tick later the prompt is enabled. |
| 8.75 s | Startup is open on line 6, “Preserving two local edits”. |
| 11–14 s | The same submitted prompt previews, opens and folds. |
| 16–20 s | The draft caret sits before “release”. The newer job finishes first and one plan step completes. |
| 23–24 s | End follows the latest work and Esc returns to the draft. |

During inspection, resize from 101×47 to 44×16 and back. Both modes keep
the same startup line and the same caret. Scroll-away yields one more body
row at 44×16. In the deployment, inspect Amsterdam while Virginia streams.
Esc leaves the table before it leaves history.

`cargo test -p newtui-catalog --lib live:: -- --nocapture` compares the
rendered cells, runtime snapshots and routed actions across Rust, JSON and
YAML. The long replay checks 25%, 40% and 60% limits separately. Each
bounded Explorer run freezes the clock, refreshes the inputs after each
key, and reaches `exhausted: true` with a 1,024-state limit.

| Fixture | Size | Keys | Depth limit | States | Transitions |
| --- | --- | ---: | ---: | ---: | ---: |
| Amsterdam, filtered | 44×12 | 10 | 32 | 636 | 6,360 |
| Startup, sticky | 36×12 | 9 | 40 | 90 | 810 |
| Startup, scroll-away | 36×12 | 9 | 40 | 84 | 756 |

For a minimal Rust definition and the standalone controls, see
[Assemble a screen](../docs/interface.md).

### Verify the Rich TUI in Newt Agent

The [session epic](https://github.com/Gilamonster-Foundation/newtui/issues/63)
also covers the live application. Newt Agent controls when the prompt
accepts input, tracks plan steps and keeps the output archive. Its tests
run separately from the offline catalog. To practice without an agent, run
[`just editor`](https://github.com/Gilamonster-Foundation/newtui/blob/7e07380275ba3e113481248f90f030283b0b6889/demos/README.md#try-the-embedded-editors)
in NewtUI and click between words in a field or the prompt.

In [Newt Agent at the tested revision](https://github.com/Gilamonster-Foundation/newt-agent/tree/e9c77e1e3158ea51da0ae5764245e68e6350d6fa)
on Unix, run these checks with tmux installed. The tests use disposable
terminals and a local mock provider. The native scrollback
checks skip their assertions when tmux is unavailable.

```sh
cargo test -p newt-tui --features rich-tui,live-spill --lib -- cockpit::session:: session_history::
cargo test -p newt-tui --features rich-tui,live-spill --lib -- --ignored --test-threads=1 rich_startup_keeps_input_disabled rich_actions_hold_the_draft rich_prompts_plan_and_draft
cargo test -p newt-tui --features rich-tui,live-spill --lib -- --ignored --test-threads=1 a_real_terminal_keeps_session_history_once a_real_terminal_reflows_a_styled_prompt
cargo test -p newt-agent --test terminal_exit_pty --test lean_surface_purity --test stdout_purity -- --test-threads=1
cargo test --locked -p newt-tui --features rich-tui,live-spill --lib -- embedded_editor_ vi_wq_
```

| Reproduction | What to check |
| --- | --- |
| [Startup](https://github.com/Gilamonster-Foundation/newt-agent/pull/3795) | Type and paste before readiness. Inspect startup with F6, resize from 80×24 to 34×13 and back, then leave with Esc. The editor has no queued input and scrollback has one summary. |
| [Action history](https://github.com/Gilamonster-Foundation/newt-agent/pull/3796) | Press F6, Shift+Tab and Right to inspect a failed command during a retry. Finish the retry and leave with End then Esc. The next insertion still lands in the middle of the draft. |
| [Prompts and plan](https://github.com/Gilamonster-Foundation/newt-agent/pull/3797) | Reject a send, accept it once, then submit a 200-line paste. Reopen its preview, inspect both ends and resize. Use F7 for the plan while reading an earlier failure. An approval owns the next answer. |
| [Native scrollback](https://github.com/Gilamonster-Foundation/newt-agent/blob/e9c77e1e3158ea51da0ae5764245e68e6350d6fa/newt-tui/src/cockpit/presenter.rs#L3189-L3221) | Repeatedly open and close a full-height view with new output arriving. All 35 numbered rows remain in order, each once, across the screen and its history. |
| [Embedded editors](https://github.com/Gilamonster-Foundation/newt-agent/pull/3798) | Set `NEWT_EDIT_MODE` to `vi`, `emacs` or `nano`. Correct a word, enter history, resize and return with Esc. Insert at the saved caret. Repeat with each preset. |
| [Piped chat](https://github.com/Gilamonster-Foundation/newt-agent/blob/e9c77e1e3158ea51da0ae5764245e68e6350d6fa/newt-cli/tests/terminal_exit_pty.rs#L270-L328) | Feed a long prompt to the CLI with and without `--plain`. The transcript contains one prompt and one reply. The preview handle and focus hints stay off the pipe. |

To test clicks, use a terminal with mouse reporting and start Newt with
`NEWT_MOUSE=1`. Type `join tests` and click **Session ready** or press F6.
Narrow the window, click the first `t` in `tests` and type `both` followed
by a space. The draft should read `join both tests` without sending
anything. In Vi, press Esc and type `gg0cwRun`. The draft should now
read `Run both tests`.

To check scrollback, open a tool result during a reply, page through it,
resize from 80×24 to 36×13 and back, and return to the editor. After exit,
count one committed prompt, one tool summary and one reply. Repeat with
`scroll_banner = true` under `[tui]` and with `NO_COLOR=1`. Expanded
detail and the unsubmitted draft stay out of the log.

The editor test accepts all 200 nonempty lines. The CLI separately limits
a submission to 64 individual requests. For a two-turn CLI replay, send a
one-line prompt, then 53 nonempty rows with 147 blank rows interspersed.
Check the first and last lines and the blank space between. Each turn has
one prompt and one reply. Pasting 200 independent requests opens a
clarification question. Press Esc to inspect that submission without
running it.

The host [keyboard and retention guide](https://github.com/Gilamonster-Foundation/newt-agent/blob/e9c77e1e3158ea51da0ae5764245e68e6350d6fa/docs/decisions/plain_scroller_tui.md#rich-startup-and-inspection-3793)
and [editing guide](https://github.com/Gilamonster-Foundation/newt-agent/blob/e9c77e1e3158ea51da0ae5764245e68e6350d6fa/docs/decisions/plain_scroller_tui.md#editing-prompts-and-answers)
cover the live application. F6 opens history and F7 opens the plan.
In the offline tour, F6 changes the banner policy and F7 cycles the
spill limit.

## Try the recursive Accordion

```sh
just catalog --item recursive_accordion
```

In `just catalog`, search for `recursive`, press Enter to keep the search,
then press `c` on Accordion. The demo fills the terminal. A tall window
shows all three levels at once.

- Press `i` twice to enter the vertical CompoundPicker. Right changes Canary
  to Full rollout and hides Traffic share. Left restores it. Tab moves to
  the next field. Type in Region to filter, then press Enter to apply the
  settings to the simulated charts.
- From Rollout settings, press Tab then `i` to enter Runbook. Tab switches
  Markdown documents. Ctrl+E toggles editing and Ctrl+S saves in memory.
- Esc returns one level. On a header, use Tab to move, Enter to fold or
  reopen, and `i` to enter. Try Telemetry → Gateway traffic and fold
  Inbound while Outbound keeps moving. Press `p` on a header to pause.
- F1 returns to the catalog. Press `c` to resume or F4 in the demo to reset.

[Watch the recording](recursive_accordion.gif) or regenerate it with
`just demo recursive_accordion`.

## Try document tabs

```sh
cargo run -p newtui-markdown --example doc_tabs
```

[Watch the recording](doc_tabs.gif) or run `just demo doc_tabs` to record it.
All documents live in memory. The demo starts with two runbooks.
In View, type `/view notes.md` and press Enter to open a third document.
Use Tab or Shift-Tab to switch and Ctrl+E to edit. Ctrl+S saves to the
demo workspace. Ctrl+R simulates an external change. Try it once on a
clean tab and again after editing. A stale save asks before overwriting.
Ctrl+W closes a tab. For unsaved work, Escape keeps it and Enter discards.
Escape exits once all changes have been saved or discarded.

`just catalog --item doc_tabs` and `cargo run --example demo --features ratatui -- doc_tabs`
exercise the core metadata fixture. The recording uses the separate Markdown
example so the default crate can stay dependency-free.

## Try the CompoundPicker

```sh
cargo run --example demo --features ratatui -- compound_picker
```

In **Pair**, press **Tab → Down → Tab → Right → Enter** to apply Orion,
Finch and High together. Restart with **Ctrl-R**. Press **Up** to choose
Atlas and watch Effort disappear. **Ctrl-N** toggles a 36-column preview.

Switch to **Deployment** with **Ctrl-G**. Press **Down** to change Region,
then **Enter** to see why Zone needs a new choice. Press **Down**, **Tab**,
**Enter** and **Right** to adjust Replicas inside Advanced. **Esc** returns
to the group summary with the draft intact. Another **Esc** cancels.

[Watch both examples](compound_picker.gif). **Ctrl-C** exits from any field.

## Try the Dialer

```sh
cargo run --example demo --features ratatui -- dialer
```

Use **←→** to adjust Density, **↓** to switch to Verbosity and **c** to
try a 20-column row. Enter applies both drafts. Esc restores both.

Press **a** for the [simulated approval prompt](../examples/support/approval.rs).
It opens on Deny. Move up to Allow, choose a scope with **←→** or **1–4**,
then move down and back up. The scope survives. Enter shows the offered ID.
Esc leaves the request unanswered. The example changes no permissions and
runs no commands.

Press **r** to start fresh, **s** for settings or **q** to quit.
[Watch the recording](dialer.gif) or try the same Density field in the Picker.

## Try the Picker

```sh
cargo run --example demo --features ratatui -- picker
```

Press **1–6** to switch examples, **F4** to restart or **Ctrl-C** to quit.
Each number loads a fresh draft. [Watch the tour](picker.gif) or
[compare all six screens](picker-skins.png).

| Key | Palette | Try it |
|---|---|---|
| 1 | Midnight | Move down to Dusk, Tab to Language, type `ru`, then preview Rust. Esc twice cancels. |
| 2 | Paper | Find Montréal by typing its airport code `yul`. |
| 3 | Lagoon | Filter From and To independently. Shift+Tab restores the first query. |
| 4 | Orchid | Browse Language in a 36-column layout. The three summaries stack above one menu. |
| 5 | Ember | Highlight Studio and press Ctrl-R. The room becomes unavailable and you must choose again. |
| 6 | Mono | Down skips Deferred. The star and cursor work without color or search. |

The [palette definitions](../examples/support/picker_demo.rs) style the same
cells the component exposes as text. The [fixtures](../examples/support/picker_scenes.rs)
supply the choices and handle form-wide keys.

## What each demo has to show

Not a feature tour — the BEHAVIOUR the acceptance properties pin, so the GIF
and the test are describing the same component:

| Demo | Shows |
|---|---|
| `accordion` | Read a CI failure during live completion, then inspect a nested deployment log |
| `recursive_accordion` | Change a rollout, read a runbook and fold individual graphs inside a nested Accordion |
| `live_session` | Revisit startup during concurrent work while a draft and independent plan stay visible |
| `deployment` | Filter hosts and inspect failed checks while another host streams |
| `doc_tabs` | Runbooks, Markdown editing, clean reload, stale warnings and confirmed discard |
| `compound_picker` | Pair selection, narrow summaries, cancellation, dependent zones and a nested dial with one final confirmation |
| `dialer` | Two independent settings, compact positions and a simulated approval with scope preview, cancellation and explicit denial |
| `picker` | Search Language, preview Rust, collapse and cancel, then apply both selections and a density change together |
| `settings` | ↑↓ through rows, ←→ dialling a value, an unreachable backend explaining itself, a door that does not dial, Esc leaving without applying |
| `sparkline` | a full history scrolling through repeated rises and falls, then a brief width change and pause/single step |
| `butterfly` | a live compact meter above a long mirrored history, with independent TX/RX wings and matching numeric rates |
| `butterfly_history` | newest-at-bottom history whose two sides rise and cool independently around one center; empty and invalid samples |
| `heat_meter` | changing utilization moving along the heat ramp, then label clipping and an exact paused step |
| `gauge` | repeated filling and draining, followed by a narrow bar and pause/single step |
| `bar` | changing latency with current units and bar length agreeing, then a brief narrow view |
| `core_grid` | twelve independently phased busy/cooling cores, full histories and current percentages matching each last sample |
| `machine_card` | one computer with changing CPU, cores, memory, GPU and network readings; the one-row-per-reading layout; nothing measured, broken readings and one pool shared by CPU and GPU |
| `checklist` | a plan finishing one step at a time under its progress header; long steps wrapping under their own text; a short view following the step in hand; compact and marks-only widths; an empty plan, a failed step with its result, and two-digit numbering |
| `diff` | unified, split and stat layouts; folded/expanded context; row windows; narrow fallback; empty and binary changes; long Unicode source with notices outside the preview |
| `bsp` | live numeric widgets inside ratio geometry, then divider/ratio edits, exact shrink/restore, narrow/empty areas and rejected NaN edits |
| `modal` | a modal docked on a 16-row screen growing and shrinking one row at a time from its granted height, zoom filling the screen and a second zoom restoring it, the MIN_ROWS floor, and a request taller than the screen clamped by the host |
| `linked_panes` | host-owned old/new ASCII text in BSP geometry; unequal correspondence, gap fallback and boundary markers; cursor-driven page windows, focus-only Tab, three link modes, empty/rejected inputs and Esc cancellation |

Numeric named demos run a deterministic synthetic stream every 250 ms; their
tapes spend 10–14 seconds showing changing readings before briefly resizing.
Space pauses/resumes, `.` advances one sample and stays paused, and `r` resets
the samples to tick zero. TX and RX have different cycles. The core demo uses
twelve different burst/cooling patterns; each displayed percentage is the
last sample in its own history. A 256-sample window fills wide views.

The catalog opts in with `--animate` or Space; ordinary launches retain their
fixed fixtures. The [activity tape](catalog/activity.tape) records moving
butterfly history and core data, then pauses/reset/steps to fixed screenshot
ticks. `n` switches between data and geometry status in an animated BSP preview.
Every clock and sample generator lives in the executable hosts; the library
builders stay pure. A deadline controls time independently of key frequency.

The diff demo and catalog share the same parsed fixtures and presentation
state. In the catalog, launch `--item diff`; optional `--geometry`,
`--row-offset`, `--column-offset` and `--expanded` arguments select a deterministic
view. Enter focuses its preview: `g` changes layout, `e` expands context, arrows
scroll rows, Shift-left/right scrolls source columns, and `n` cycles complete
notice messages. Plain left/right changes preview width. F1 returns to browsing.
The named `demo diff` uses the same controls, with `f` for fixtures and `q` to exit.
Its tape honors `NEWTUI_DEMO_BIN` when Cargo's target directory is external.

The BSP demo shares geometry and widget samples with `just catalog --item bsp`.
Optional `--ratio 0.8` and `--shrunk` select deterministic initial states. Enter
focuses the catalog preview, Tab selects a divider, up/down changes its ratio,
`s` shrinks/restores, and `x` attempts a rejected NaN edit. Left/right changes
preview width; F1 returns to browsing. The named `demo bsp` uses the same keys,
with `f` for fixtures and `q` to exit. Status compares the last demo edit at the
current viewport size; it never measures pane content or runs reflow timers.

The modal demo shares `ModalPreview` with `just catalog --item modal`. Enter
focuses the catalog preview; Shift-up/down steps the height one row from what
is on screen, and `z` zooms and restores. `+` and `-` step too, because VHS
cannot send a shifted arrow, so the tape uses them. Plain arrows do nothing to the
height, because they belong to the modal's content. The preview is the modal's
screen: its height is what the host grants, and the status reports requested
and granted rows. The named `demo modal` uses the same keys, with `f` for
fixtures and `q` to exit.

The linked-pane demo shares actual `LinkedPanes` navigation and ASCII source
fixtures with `just catalog --item linked_panes --width 88`. Arrow and page
keys move the selected row; Tab changes focus without remapping; `l` cycles
Locked, Proportional and Unlinked modes. An `=` marks a mapped row; an anchor
is a boundary reported outside the source, never a highlighted adjacent row.
`>` and `.` distinguish the active and other stored cursors; `@` gives the
window's first row. The named host uses `f` for fixtures and `r` for reset.
Esc shows cancellation without closing the recorder, and `q` closes it.

A demo that only shows the happy path is advertising, not documentation.
