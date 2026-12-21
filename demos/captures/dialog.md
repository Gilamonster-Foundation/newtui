# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: 47d4b3a0f765a4135a057ba9e20687cf3c2366b6
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/dialog.tape

```text
Output demos/dialog.gif

Require script
Set Shell "bash"
Set Width 1052
Set Height 682
Set FontSize 16
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set Framerate 10
Set CursorBlink false
Set Padding 14
Set TypingSpeed 1ms

# Coordinates are one-based in a 102 by 32 child terminal.
Hide
Type `export NEWTUI_DIALOG_BIN="${NEWTUI_DIALOG_BIN:-./target/debug/examples/dialog}"`
Enter
Type `button() { printf '\033[<%s;%s;%s%s' "$1" "$2" "$3" "$4"; }`
Enter
Type `drag() { button 0 "$1" "$2" M; shift 2; while (( $# )); do x="$1"; y="$2"; shift 2; button 32 "$x" "$y" M; sleep .16; done; button 0 "$x" "$y" m; }`
Enter
# Read line 09, scan the recovery steps and move the window by its title.
Type `overlay() { sleep 1.6; drag 10 23 37 23 65 23 92 23; sleep 1.1; drag 92 23 65 23 37 23 10 23; sleep .45; drag 94 12 94 14 94 15 94 17 94 18 94 20 94 21; sleep .95; drag 14 7 15 7 16 8 17 8 18 9 19 9; sleep .9; }`
Enter
# F2 shows the same review in the accordion. Switch the theme and confirm.
Type `inline() { printf '\033OQ'; sleep 1.25; printf '\033[18~'; sleep .85; printf '\t'; sleep .55; printf '\t'; sleep .85; printf '\r'; sleep 2.4; printf '\003'; }`
Enter
Type `(overlay; inline) | script -qefc 'stty cols 102 rows 32; exec "$NEWTUI_DIALOG_BIN"' /dev/null`
Enter
Wait+Screen /Review change/
Show
Sleep 12900ms
Hide
Sleep 3s
```
