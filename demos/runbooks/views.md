## Plain Markdown

~~~text
# Inspect a long session

Wait for the input to become ready. Use Tab to inspect the startup log while a retry runs.

  ┌─ newtui
  │ version: 1
  │ root:
  │   id: session
  │   kind: frame
  │   children:
  │     - { id: banner, slot: header, kind: status, source: status, pin: on_reach }
  │     - id: history
  │       slot: body
  │       kind: accordion
  │       source: events
  │       window_percent: 40
  │       preview_rows: 3
  │     - { id: plan, slot: above_input, kind: accordion, source: steps, hide_when_empty: true }
  │     - { id: prompt, slot: footer, kind: input, source: draft, max_rows: 3, enabled: ready, role: input }

## Return to work

Press End to follow new activity. Press Esc to return to the editor.

  ┌─ text
  │ This ordinary example is only a note.
~~~

## Terminal at 62 × 15

~~~text
 TOUR  Session offline                 Alt+e fields  F10 keys
  The editor stays at the bottom.
  NEWT    orchard / gateway    main               * Starting
   v  Starting session                            34-36 / 36
   | 34  Attaching the event stream
   | 35  Starting the session clock
   | 36  Opening session







  > Starting...    input disabled
~~~
