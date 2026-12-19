# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 04e2612d094b1690d8f6aab54212d699410baefd
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/live_session.tape

```text
Output demos/live_session.gif

Set Shell "bash"
Set Width 1030
Set Height 900
Set FontSize 16
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set Framerate 8
Set CursorBlink false
Set Padding 14

Hide
Type `"${NEWTUI_CATALOG_BIN:-./target/debug/newtui-catalog}" --item live_session --theme dark`
Enter
Wait+Screen /Starting session/
Show
Sleep 30s
Hide
Ctrl+C
Sleep 300ms
```
