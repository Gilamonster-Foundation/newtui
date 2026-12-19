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
