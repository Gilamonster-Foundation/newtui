Output demos/fold_list.gif

Set Shell "bash"
Set Width 1280
Set Height 760
Set FontSize 16
Set FontFamily "Menlo"
Set Theme "Catppuccin Mocha"
Set CursorBlink false
Set Padding 16

Hide
Type `"${NEWTUI_DEMO_BIN:-./target/debug/examples/demo}" fold_list`
Enter
Wait+Screen /collapsed \/ normal/
Sleep 500ms
Show
Sleep 1s
Space
Sleep 1s
Down 4
Sleep 1s
PageDown 2
Sleep 1s
Tab 3
Sleep 800ms
Space
Sleep 1s
Type "aaa"
Sleep 1s
Up 2
Sleep 800ms
Type "a"
Sleep 1s
Type "d"
Sleep 800ms
Space
Sleep 800ms
Shift+Tab
Shift+Tab
Shift+Tab
Sleep 1s
Left 2
Sleep 1s
Right 2
Type "ffff"
Sleep 1s
Space
PageDown 3
Sleep 1s
Tab 6
Sleep 1s
Escape
Sleep 1s
Type "r"
Sleep 500ms
Type "q"
Sleep 200ms
