# Inspect a deployment

Inspect Amsterdam while Virginia keeps deploying. Open the results table for the failed host.

## Status

Allow the header to scroll away to make space for results.

```newtui-part console
id: banner
slot: header
kind: status
source: status
pin: scroll
```

## Host results

Group work by host. Inspect one host while another is updating.

```newtui-part console
id: history
slot: body
kind: accordion
source: hosts
window_percent: 40
preview_rows: 3
```

## Filter

Keep a one-line filter below the results.

```newtui-part console
id: query
slot: footer
kind: input
source: filter
max_rows: 1
role: input
```

## Return to work

Press End to follow new activity. Press Esc to return to the editor.

```text
This ordinary example is only a note.
```
