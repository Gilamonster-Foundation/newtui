# Inspect a deployment

Inspect Amsterdam while Virginia keeps deploying. Open the results table for the failed host.

```newtui
version: 1
root:
  id: console
  kind: frame
  children:
    - { id: banner, slot: header, kind: status, source: status, pin: scroll }
    - { id: history, slot: body, kind: accordion, source: hosts, window_percent: 40, preview_rows: 3 }
    - { id: query, slot: footer, kind: input, source: filter, max_rows: 1, role: input }
```

## Return to work

Press End to follow new activity. Press Esc to return to the editor.

```text
This ordinary example is only a note.
```
