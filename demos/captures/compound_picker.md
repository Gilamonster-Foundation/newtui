# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 2a5b2d337c99cbe098af5e0c578a899f3cfbff5c
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/compound_picker.tape

```text
Output demos/compound_picker.gif

Set Shell "bash"
Set Width 1050
Set Height 474
Set FontSize 18
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 18

Hide
Type `"${NEWTUI_DEMO_BIN:-./target/debug/examples/demo}" compound_picker`
Enter
Wait+Screen /COMPOUND PICKER/
Sleep 400ms
Show
Sleep 1400ms
Tab
Sleep 900ms
Down
Sleep 1s
Tab
Sleep 800ms
Right
Sleep 1s
Enter
Sleep 1500ms
Ctrl+R
Sleep 500ms
Up
Sleep 1100ms
Tab
Sleep 800ms
Shift+Tab
Down
Sleep 600ms
Tab
Down
Ctrl+N
Sleep 1500ms
Tab
Right
Sleep 1100ms
Escape
Sleep 1200ms
Ctrl+N
Ctrl+G
Sleep 1300ms
Down
Sleep 1200ms
Enter
Sleep 1400ms
Down
Sleep 1s
Tab
Sleep 900ms
Enter
Sleep 900ms
Right
Sleep 1s
Escape
Sleep 900ms
Enter
Sleep 750ms
Enter
Sleep 1500ms
Hide
Type "q"
Sleep 200ms
```
