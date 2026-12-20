# Inspect a deployment

Inspect Amsterdam while Virginia keeps deploying. Open the results table for the failed host.

```mermaid
%% newtui
flowchart TB
    console["Deployment console"] --> banner["Status"]
    console --> history["Host results"]
    console --> query["Filter"]
```

## Bind the controls

Use the edges above for containment and the slots below for placement.

```newtui-map console
- { id: query, slot: footer, kind: input, source: filter, max_rows: 1, role: input }
- { id: history, slot: body, kind: accordion, source: hosts, window_percent: 40, preview_rows: 3 }
- { id: banner, slot: header, kind: status, source: status, pin: scroll }
```

## Return to work

Press End to follow new activity. Press Esc to return to the editor.

```text
This ordinary example is only a note.
```
