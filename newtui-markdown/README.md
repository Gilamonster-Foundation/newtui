# Markdown document tabs

Run `cargo run -p newtui-markdown --example doc_tabs` to [try the runbook demo](../demos/README.md#try-document-tabs).
This git-only workspace member adds editable Markdown to [DocTabs](../docs/CATALOG.md#doc_tabs--document-tabs).
The default NewtUI build has no runtime dependencies.

## Host contract

1. Call `MarkdownTabs::open(id, title, source)`. Choose a stable, unique ID for
   each open document. Reopening that ID preserves the current buffer.
2. Draw `newtui::render_doc_tabs(frame, area, model.tabs(), style)` and pass
   the returned rectangle to `model.draw_body(frame, body)`. Display the
   confirmation footer from `model.tabs().view()` and warn on stale tabs.
3. Feed keys to `handle`. While `tabs().confirming()` is true, forward every
   key, including unmapped input as `Key::Other`, before host shortcuts.
   A close removes the buffer. A surface dismissal leaves it in the model.
   Keep the model alive or guard application exit while any edits remain.
4. Map a save command to `model.save(|id, source| ...)`. The callback owns
   persistence and reports success or failure. Forward external revisions to
   `external_change`. Clean tabs reload and clamp their scroll position.
   Dirty tabs keep their buffer and gain a warning. `Save::Stale` skips the
   callback. After explicit operator consent the host may call `overwrite`.
   Check for intervening revisions in the write callback if storage is shared.

View uses Scrybe, with arrows, Home, End and page keys for scrolling. Edit
uses plain text with grapheme navigation, Home, End, Enter, Backspace and
Ctrl+D for forward delete. The host can map Delete to Ctrl+D. Each tab uses
one source string. `RawContentId` identifies the saved bytes and cached
rendering. Switching mode preserves the insertion point. The editor is
intended for small documents and does linear work per edit.

## Renderer compatibility

The published [scrybe-ratatui 0.7.0](https://crates.io/crates/scrybe-ratatui/0.7.0)
requires Ratatui 0.29 and unicode-width 0.2.0. The local, unpublished
[scrybe-ratatui](scrybe-ratatui/) port adapts the Apache-2.0 renderer and
its tests to Ratatui 0.30.2 and unicode-width 0.2.2. Copyright 2026 Shawn
Hartsock and contributors. See the [Apache license](../LICENSE).

The port keeps the default renderer, omits optional syntax highlighting
and measures wrapped rows with Ratatui's own `Paragraph::line_count`
(`unstable-rendered-line-info`). The parser is the published `scrybe-core`
0.7.0. Once Scrybe ships a compatible renderer, switch the path dependency
to the published release, remove the port and its workspace and gate entries,
and rerun the rendering and scroll tests. Neither Scrybe crate depends on
NewtUI.

## License inventory

Checked the locked normal and build dependencies across all targets with
`cargo tree -p newtui-markdown --locked --target all -e normal,build --prefix none --format '{p}'`
and matched every name and version to `cargo metadata --locked --format-version 1`.
The 157 packages, including the local packages, resolve to one Ratatui
version (0.30.2). Each offers MIT or Apache-2.0 except `foldhash` (Zlib).
`unicode-ident` also requires Unicode-3.0. This counts the legacy slash
syntax as alternatives. Retain the applicable licenses, copyright notices
and attribution when distributing. The optional highlighter is absent.
