# A runbook you can read and run

Open [the session](session.md) in any Markdown reader. Its instructions,
layout and ordinary code example are just text. To operate the same screen
offline, explicitly give the catalog that file.

```sh
just catalog --runbook demos/runbooks/session.md --ascii
just catalog --runbook demos/runbooks/deployment-diagram.md --theme light
```

[Compare the rendered page and a 62 × 15 terminal](views.md). The test
`plain_reader_and_explicit_loader_show_the_same_runbook` reproduces both
from the same file using Scrybe and the live catalog renderer.

| Authoring choice | Session | Deployment |
| --- | --- | --- |
| One explicit YAML block | [Read](session.md) | [Read](deployment.md) |
| Sections with component declarations | [Read](session-sections.md) | [Read](deployment-sections.md) |
| Mermaid with a companion map | [Read](session-diagram.md) | [Read](deployment-diagram.md) |

## Make a change

Copy [session.md](session.md). Remove this one line and run the copy with
`--runbook`. After submission the history now sits directly above input.
The same service still supplies the draft and steps.

```diff
-    - { id: plan, slot: above_input, kind: accordion, source: steps, hide_when_empty: true }
```

In the sections version remove the Plan section. In the diagram version
remove both the edge to `plan` and its map entry. Removing just one gives
a diagnostic with the runbook line number. No host code changes.

## What to support

**Prefer one `newtui` block containing the existing versioned YAML.**
It works as a standalone layout when extracted. A reader sees every
binding once. For a short procedure, keep the explanation outside the
fence. Leave the other two forms in this catalog experiment.

| Form | What the reader gets | Fidelity and maintenance |
| --- | --- | --- |
| Explicit block | A complete layout in one place | The original schema, including explicit labels, roles, gates and policies. One edit removes the plan. |
| Sections | Each level-two heading labels the following control for the reader | One `newtui-part FRAME` YAML mapping per section. Document order defines siblings. The frame ID repeats. Moving prose can separate it from its control. |
| Diagram | A containment sketch even in a reader without a diagram renderer | A marked `mermaid` fence and a `newtui-map FRAME` YAML list must agree on every ID. Edge order defines siblings. Map order is deliberately reversed in the examples. Slots alone place controls. |

The sections and diagram experiments express the two fixture frames
exactly. They assume version 1 and a single frame. They cannot describe
nested frames or arbitrary frame metadata. Headings and diagram labels
belong to the reader. Only an explicit YAML `label` changes the typed
control. Normalization preserves the control tree. Comments and source formatting
stay in the original document. The loader never rewrites its input.

## Deliberate limits

The catalog accepts only top-level fenced declarations on explicit
`--runbook` loads. A quoted block, an example inside a longer fence, a
plain diagram, pasted input and an ordinary Markdown tab remain inert.
The host provides a fixed list of offline bindings. Layouts cannot run
commands. Unknown fields and bindings go through the same validator as
`--layout`.

A diagram starts with `%% newtui` followed by `flowchart TB`. Each edge
occupies one line with one `-->`. Endpoints are ASCII IDs beginning with a
letter, optionally followed by a simple quoted label. The frame is the
only parent. Duplicate edges, cycles, missing IDs, multiple parents,
clicks, chained edges and unsupported syntax report source lines.
Geometry and renderer coordinates play no part.

Scrybe already renders the passive document. Its fenced-code nodes keep
the language and content but lose source ranges. The catalog uses the
same pulldown-cmark parser with offsets for diagnostics. The existing
`newtui-mermaid` adapter projects Merman reports into terminal cells and
requires Rust 1.95. Both example diagrams rendered with that adapter.
Recovering containment from those cells would lose source order. The
catalog checks the small source grammar directly and stays on Rust 1.88.
The default library gains no dependencies.

## Reproduce the comparison

```sh
cargo test -p newtui-catalog --lib runbook
```

The replay compares each tree and content ID to Rust, JSON and YAML.
It checks the same frames, visible row ranges and action traces at six
points, including a 35 × 11 terminal and a return to full size. Separate
tests check the plan edit, diagnostics, inert examples and both published
renderings.
