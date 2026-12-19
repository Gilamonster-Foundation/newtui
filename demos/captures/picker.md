# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 8a2419b2daa8971a23e6bd776f69a88f21946ab5
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/picker.tape

```text
Output demos/picker.gif

Set Shell "bash"
Set Width 1040
Set Height 510
Set FontSize 18
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 18

Hide
Type `"${NEWTUI_DEMO_BIN:-./target/debug/examples/demo}" picker`
Enter
Wait+Screen /Editor preferences/
Sleep 400ms
Show
Sleep 1s
Down
Sleep 700ms
Tab
Sleep 850ms
Type "ru"
Sleep 600ms
Down
Sleep 1s
Escape
Sleep 600ms
Escape
Sleep 1s
Type "r"
Sleep 400ms
Down
Tab
Down
Sleep 600ms
Tab
Right
Sleep 800ms
Enter
Sleep 1100ms

Type "2"
Sleep 1300ms
Down 4
Sleep 900ms
Type "yu"
Sleep 1400ms

Type "3"
Sleep 1100ms
Type "li"
Down
Sleep 900ms
Tab
Sleep 900ms
Type "icn"
Sleep 1s
Shift+Tab
Sleep 1200ms

Type "4"
Sleep 1200ms
Down
Sleep 800ms
Down
Sleep 800ms
Down
Sleep 1300ms

Type "5"
Sleep 800ms
Down
Sleep 900ms
Ctrl+R
Sleep 1600ms
Down 2
Sleep 1s

Type "6"
Sleep 1200ms
Down
Sleep 1100ms
Down
Sleep 900ms
Enter
Sleep 1200ms
Hide
Type "q"
Sleep 200ms
```
