# Inspect a long session

Wait for the input to become ready. Use Tab to inspect the startup log while a retry runs.

```mermaid
%% newtui
flowchart TB
    session["Session frame"] --> banner["Status"]
    session --> history["History"]
    session --> plan["Plan"]
    session --> prompt["Input"]
```

## Bind the controls

Use the edges above for containment and the slots below for placement.

```newtui-map session
- { id: prompt, slot: footer, kind: input, source: draft, max_rows: 3, enabled: ready, role: input }
- { id: plan, slot: above_input, kind: accordion, source: steps, hide_when_empty: true }
- { id: history, slot: body, kind: accordion, source: events, window_percent: 40, preview_rows: 3 }
- { id: banner, slot: header, kind: status, source: status, pin: on_reach }
```

## Return to work

Press End to follow new activity. Press Esc to return to the editor.

```text
This ordinary example is only a note.
```
