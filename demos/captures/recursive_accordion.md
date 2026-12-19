# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: b36eafdcc5a973eb3fd2a2a1fd964020e7364988
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/recursive_accordion.tape

```text
Output demos/recursive_accordion.gif

Set Shell "bash"
Set Width 940
Set Height 1000
Set FontSize 14
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 16

Hide
Type `"${NEWTUI_CATALOG_BIN:-./target/debug/newtui-catalog}" --item recursive_accordion`
Enter
Wait+Screen /Egress/
Sleep 250ms
Show
Sleep 1300ms
Type "p"
Type@450ms "ii"
Sleep 850ms
Right
Sleep 1200ms
Left
Tab
Right
Sleep 1050ms
Tab
Sleep 850ms
Type@170ms "east"
Sleep 800ms
Enter
Sleep 850ms
Tab
Type "i"
Sleep 850ms
Tab
Sleep 1300ms
Escape
Sleep 400ms
Enter
Sleep 800ms
Enter
Sleep 900ms
Escape
Sleep 400ms
Enter
Sleep 800ms
Tab
Type "p"
Sleep 1100ms
Type "i"
Tab
Type "i"
Sleep 800ms
Enter
Sleep 1600ms
Enter
Sleep 1300ms
Hide
Ctrl+C
Sleep 300ms
```
