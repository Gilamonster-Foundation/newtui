# Changelog

## [Unreleased]

Show one computer's CPU, memory, GPU, network and processes with `machine_card`. It fits a full panel or one row per reading, marks anything that was not measured, and charts memory shared by the CPU and GPU once.

## [0.2.1] — Dialog buttons that fit

Choose a row, a column or automatic layout with `Dialog::set_response_layout`. Long labels can use the full width of the dialog. When only some responses fit, the projected page controls let users reach the rest without answering.

Existing callers keep the horizontal row. The Rust core still has no default runtime dependencies.

[Dialog guide](https://github.com/Gilamonster-Foundation/newtui/blob/v0.2.1/docs/interface.md#lay-out-dialog-buttons) · [Compare with 0.2.0](https://github.com/Gilamonster-Foundation/newtui/compare/v0.2.0...v0.2.1)

## [0.2.0] — Declarative terminal interfaces

Define a terminal screen in Rust, JSON or YAML. Bind its controls to your data and let NewtUI handle layout, focus and input routing. Your application decides what each action does.

- Keep a prompt visible while activity scrolls and a plan folds above it.
- Show the same dialog inside an accordion or over the screen. Let users drag the title, resize the window and scroll long lines. Get a typed result when they answer or dismiss it.
- Embed Emacs, Nano or Vi editors in prompts and forms. Remap shortcuts in the host.

![A review dialog scrolling a runbook and returning a typed answer](https://raw.githubusercontent.com/Gilamonster-Foundation/newtui/v0.2.0/demos/dialog.gif)

### Get started

```sh
cargo add newtui@0.2.0
```

Typed Rust layouts have no default runtime dependencies. Enable `layout-documents` to read JSON or YAML, `editor` for editable fields and `ratatui` for the renderer. Rust 1.88 or later is required.

[Build a screen](https://github.com/Gilamonster-Foundation/newtui/blob/v0.2.0/docs/interface.md) · [Browse the widget catalog](https://github.com/Gilamonster-Foundation/newtui/blob/v0.2.0/docs/WIDGETS.md) · [Compare with 0.1.1](https://github.com/Gilamonster-Foundation/newtui/compare/v0.1.1...v0.2.0)

[0.2.0]: https://github.com/Gilamonster-Foundation/newtui/releases/tag/v0.2.0
