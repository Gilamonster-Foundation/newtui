# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: c2d6a5d7d349a12c340a2201095a11fa0d8d5014
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/doc_tabs.tape

```text
Output demos/doc_tabs.gif

Set Shell "bash"
Set Width 1050
Set Height 562
Set FontSize 18
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 18

Hide
Type `"${NEWTUI_DOC_TABS_BIN:-./target/debug/examples/doc_tabs}"`
Enter
Wait+Screen /DOCUMENT TABS/
Sleep 350ms
Show
Sleep 1600ms
Tab
Sleep 1100ms
Ctrl+R
Sleep 1500ms
Type@75ms "/view notes.md"
Sleep 500ms
Enter
Sleep 1500ms
Ctrl+E
Sleep 850ms
Right@20ms 13
Type@95ms " - West"
Sleep 750ms
Ctrl+S
Sleep 1150ms
Ctrl+E
Sleep 950ms
Tab
Sleep 950ms
Ctrl+E
Right@20ms 14
Type@85ms " - Canary"
Sleep 700ms
Ctrl+R
Sleep 1800ms
Ctrl+W
Sleep 1700ms
Escape
Sleep 1100ms
Ctrl+E
Sleep 1000ms
Ctrl+W
Sleep 1350ms
Enter
Sleep 1500ms
Hide
Escape
Sleep 200ms
```
