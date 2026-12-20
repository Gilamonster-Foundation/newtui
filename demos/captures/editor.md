# Capture reproduction inputs

Generated from the real terminal host using the checked-in tapes below.

Source revision: a3e3d7d7fbc2ee418d8b463bbd9cf42c83d5e234
Recorder: vhs version v0.11.0 (c6af91a)
Working tree: includes the reviewed changes accompanying these captures.

## demos/editor.tape

```text
Output demos/editor.gif

Require script
Set Shell "bash"
Set Width 1400
Set Height 620
Set FontSize 16
Set FontFamily "DejaVu Sans Mono"
Set Theme "Catppuccin Mocha"
Set Framerate 8
Set CursorBlink false
Set Padding 14
Set TypingSpeed 1ms

# Feed the real terminal application key presses and SGR button reports.
# A 134 x 30 child terminal keeps the field coordinates independent of font metrics.
Hide
Type `export NEWTUI_CATALOG_BIN="${NEWTUI_CATALOG_BIN:-./target/debug/newtui-catalog}"`
Enter
Type `click() { printf '\033[<0;%s;%sM\033[<0;%s;%sm' "$1" "$2" "$1" "$2"; sleep .48; }`
Enter
Type `typeword() { local s="$1"; while [[ -n "$s" ]]; do printf '%s' "${s:0:1}"; s="${s:1}"; sleep .13; done; }`
Enter
Type `play() { sleep 1.2; printf '\025'; typeword eu-east; sleep .7; click 80 9; typeword -blue; sleep .7; printf '\t'; sleep .8; printf '\033'; sleep .6; typeword gg0v; typeword lllll; sleep .8; printf 'c'; typeword Run; sleep 1.1; click 91 30; sleep 1.8; click 7 4; sleep 1.4; click 7 4; sleep .7; click 81 9; sleep 1.5; printf '\003'; }`
Enter
Type `play | script -qefc 'stty cols 134 rows 30; exec "$NEWTUI_CATALOG_BIN" --item editor --editor vi --bind fields=F12' /dev/null`
Enter
Wait+Screen /Deployment draft/
Show
Sleep 15s
Hide
Sleep 2s
```
