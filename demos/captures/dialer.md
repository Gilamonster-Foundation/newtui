# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 41440ffab5965178fee04101ab73491c159b0970
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/dialer.tape

```text
Output demos/dialer.gif

Set Shell "bash"
Set Width 920
Set Height 456
Set FontSize 18
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 18

Hide
Type `"${NEWTUI_DEMO_BIN:-./target/debug/examples/demo}" dialer`
Enter
Wait+Screen /Interface preferences/
Sleep 400ms
Show
Sleep 1500ms
Right
Sleep 900ms
Down
Sleep 1s
Right
Sleep 700ms
Right
Sleep 1s
Type "c"
Sleep 1200ms
Type "c"
Enter
Sleep 1400ms
Type "a"
Sleep 1500ms
Up
Sleep 1s
Right
Sleep 1s
Down
Sleep 1s
Up
Sleep 800ms
Type "4"
Sleep 1s
Right
Sleep 600ms
Escape
Sleep 1200ms
Type "r"
Sleep 950ms
Enter
Sleep 1400ms
Hide
Type "q"
Sleep 200ms
```
