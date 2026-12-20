# Inspect a long session

Wait for the input to become ready. Use Tab to inspect the startup log while a retry runs.

## Status

Keep the current state in view when the session fills the screen.

```newtui-part session
id: banner
slot: header
kind: status
source: status
pin: on_reach
```

## History

Limit each stream to 40% of the body and preview the first three prompt rows.

```newtui-part session
id: history
slot: body
kind: accordion
source: events
window_percent: 40
preview_rows: 3
```

## Plan

Show progress above the draft while there are steps to inspect.

```newtui-part session
id: plan
slot: above_input
kind: accordion
source: steps
hide_when_empty: true
```

## Input

Keep the last three rows for writing once the session is ready.

```newtui-part session
id: prompt
slot: footer
kind: input
source: draft
max_rows: 3
enabled: ready
role: input
```

## Return to work

Press End to follow new activity. Press Esc to return to the editor.

```text
This ordinary example is only a note.
```
