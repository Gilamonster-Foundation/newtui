# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 0fc6962f329c4cf2476d511d7b7232f596a2774f
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/accordion.tape

```text
Output demos/accordion.gif

Set Shell "bash"
Set Width 1050
Set Height 574
Set FontSize 18
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 18

Hide
Type `"${NEWTUI_DEMO_BIN:-./target/debug/examples/demo}" accordion`
Enter
Wait+Screen /Integration tests/
Sleep 350ms
Show
Sleep 1200ms
Down
Sleep 1100ms
Down
Sleep 1200ms
Type "p"
Sleep 900ms
Type "."
Sleep 650ms
Type "p"
Wait+Screen /Smoke tests/
Sleep 1600ms
Type "e"
Sleep 1500ms
Type "n"
Sleep 1400ms
Type "n"
Sleep 750ms
Type "d"
Sleep 1300ms
Type "i"
Sleep 850ms
Tab
Sleep 650ms
Enter
Sleep 2100ms
Escape
Sleep 1100ms
Left
Sleep 1300ms
Hide
Type "q"
Sleep 300ms
```
