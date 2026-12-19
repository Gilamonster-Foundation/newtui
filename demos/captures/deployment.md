# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 04e2612d094b1690d8f6aab54212d699410baefd
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/deployment.tape

```text
Output demos/deployment.gif

Set Shell "bash"
Set Width 1030
Set Height 900
Set FontSize 16
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Latte"
Set Framerate 8
Set CursorBlink false
Set Padding 14

Hide
Type `"${NEWTUI_CATALOG_BIN:-./target/debug/newtui-catalog}" --item deployment --theme light`
Enter
Wait+Screen /Amsterdam/
Show
Sleep 15s
Hide
Ctrl+C
Sleep 300ms
```
