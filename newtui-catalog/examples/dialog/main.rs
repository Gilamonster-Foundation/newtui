//! An offline Newt Agent host. The labels and decisions live in a layout
//! document. Only this example knows what a revision request means.
mod controls;
mod paint;
#[cfg(test)]
mod tests;

use controls::{Action, Controls};
use newtui::{
    components::accordion::Item,
    editor::{Edit, Editor},
    interface::{
        dialog::{Command, Dialog, Format as TextFormat, Placement, Spec, Step},
        documents::{self, Format},
        runtime::{Effect, Entry, Extent, Inputs, Runtime},
        Address, Bindings, Bound, Control, Slot, Source,
    },
    layout::Rect,
};
use ratatui::{
    crossterm::{
        event::{
            self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind, MouseButton,
            MouseEventKind,
        },
        execute,
    },
    text::Text,
    widgets::{Paragraph, Wrap},
};
use std::io;

const LAYOUT: &str = include_str!("../../../demos/layouts/dialog.yaml");
const PROMPT: &str="## Update the rollback runbook?\n\nNewt prepared one edit to **ops/rollback.md**. Check the thresholds before deciding.";
const PATCH: &str = " 01  # Roll back the canary
 02
 03  Region           Error rate     Target
 04  West                 2.40 %     0.20 %
 05  East                 0.08 %     0.20 %
 06
 07  ## Before you start
 08  - Check the last stable deployment.
 09  - Confirm that the incident owner has acknowledged the increase in failed requests.
 10  - Keep the current traffic sample for comparison.
 11
 12  ## Recovery
 13  1. Pause the rollout in West.
 14  2. Restore traffic to the stable release.
 15  3. Watch errors for five minutes.
 16  4. Record the recovery time.
 17
 18  Leave **East** unchanged.";

#[derive(Debug, PartialEq, Eq)]
enum Reply {
    Revise,
    Skip,
    Apply,
    Dismissed,
}

fn resolve(name: &str) -> Option<Reply> {
    Some(match name {
        "revise" => Reply::Revise,
        "skip" => Reply::Skip,
        "apply" => Reply::Apply,
        "dismissed" => Reply::Dismissed,
        _ => return None,
    })
}

fn bindings() -> Bindings {
    Bindings::from([
        ("work", Source::Entries),
        ("status", Source::Status),
        ("draft", Source::Editor),
        ("prompt", Source::Host),
        ("preview", Source::Host),
    ])
}

fn runtime(layout: Bound) -> Runtime {
    let mut runtime = Runtime::new(layout, "input");
    let mut data = Inputs::default();
    data.metrics.sizes.insert("status".into(), Extent::rows(3));
    data.metrics.sizes.insert("draft".into(), Extent::rows(2));
    data.entries.insert(
        "work".into(),
        vec![
            Entry::Activity(Item::new("read", "Read deployment report", "Done")),
            Entry::Activity(
                Item::new("review", "Prepare runbook update", "Review")
                    .active(true)
                    .child("preview", 24),
            ),
        ],
    );
    runtime
        .refresh(&data, Rect::default())
        .expect("unique example items");
    runtime
}

fn target() -> Address {
    Address::node("activity").occurrence("review")
}

fn body(block: &newtui::interface::dialog::Block) -> Text<'static> {
    let source = match block.source.as_str() {
        "prompt" => PROMPT,
        "preview" => PATCH,
        _ => unreachable!("validated example sources"),
    };
    match block.format {
        TextFormat::Markdown => newtui_markdown::MarkdownDoc::new(source).rendered().clone(),
        TextFormat::Preformatted => Text::raw(source),
    }
}

fn paragraph<'a>(text: &'a Text<'static>, wrap: bool) -> Paragraph<'a> {
    let p = Paragraph::new(text.clone());
    if wrap {
        p.wrap(Wrap { trim: false })
    } else {
        p
    }
}

fn project(d: &mut Dialog<Reply>, texts: &[Text<'static>], area: Rect) {
    if d.runtime().viewport() != area {
        d.resize(area);
    }
    let mut next = texts.iter();
    d.project(|block, width| {
        let text = next.next().expect("one text per block");
        let pad = if block.format == TextFormat::Markdown && width > 4 {
            2
        } else {
            0
        };
        (
            text.width() + usize::from(pad),
            paragraph(text, block.wrap).line_count(width - pad),
        )
    });
}

struct Host {
    layout: Bound,
    keys: Controls,
    draft: Editor,
    outcome: Option<String>,
}

impl Host {
    fn new(keys: Controls, layout: Bound) -> io::Result<Self> {
        let mut draft = Editor::single_line(Edit::Emacs);
        draft.set_text("Keep the change local.");
        let mut rt = runtime(layout.clone());
        Dialog::open(&mut rt, target(), resolve).map_err(io::Error::other)?;
        Ok(Self {
            layout,
            keys,
            draft,
            outcome: None,
        })
    }

    fn change(&mut self, action: Action) {
        let mut next = self.layout.definition().clone();
        let Control::Frame(children) = &mut next.root.control else {
            unreachable!()
        };
        let spec = children
            .iter_mut()
            .find(|n| n.slot == Some(Slot::Body))
            .unwrap()
            .dialog
            .as_deref_mut()
            .unwrap();
        match action {
            Action::Place => {
                spec.placement = if spec.placement == Placement::Screen {
                    Placement::Parent
                } else {
                    Placement::Screen
                }
            }
            Action::Mode => spec.modal = !spec.modal,
            Action::Style => self.keys.swap_style(),
            Action::Wrap => {
                for b in &mut spec.blocks {
                    if b.format == TextFormat::Preformatted {
                        b.wrap = !b.wrap;
                    }
                }
            }
            _ => {}
        }
        self.layout
            .replace(next, &bindings())
            .expect("valid variation");
        self.outcome = None;
    }

    fn spec(&self) -> &Spec {
        self.layout
            .node("activity")
            .unwrap()
            .dialog
            .as_deref()
            .unwrap()
    }

    fn receive(&mut self, step: Step<Reply>, key: Option<event::KeyEvent>, rt: &Runtime) {
        match step {
            Step::Closed(reply) => self.outcome = Some(format!("Closed({reply:?})")),
            Step::Completed(reply) => self.outcome = Some(format!("Completed({reply:?})")),
            Step::Background(i) => match i.effect {
                Effect::Edit(_) => {
                    if let Some(k) = key {
                        self.draft.handle(k.into());
                    }
                }
                Effect::Pointer { column, .. }
                    if i.target.as_ref().is_some_and(|a| a.node == "input") =>
                {
                    let rect = paint::draft_area(rt);
                    if let Some(p) = rt.region("input") {
                        self.draft
                            .click(rect, p.region.area.x.saturating_add(column), rect.y);
                    }
                }
                _ => {}
            },
            Step::Handled => {}
        }
    }

    fn open<'a>(&self, rt: &'a mut Runtime) -> io::Result<Dialog<'a, Reply>> {
        let mut d = Dialog::open(rt, target(), resolve).map_err(io::Error::other)?;
        d.set_scrollbars(self.keys.bars);
        // The preview scrolls while the first answer remains selected.
        d.command(Command::NextBlock);
        Ok(d)
    }

    // Toolbar presses and shortcuts use the same actions. Presentation
    // controls change the live session without issuing a response.
    fn live_action(
        &mut self,
        action: Action,
        d: &mut Dialog<Reply>,
        key: Option<event::KeyEvent>,
    ) -> Option<Action> {
        match action {
            Action::Style => {
                self.keys.swap_style();
                d.set_scrollbars(self.keys.bars);
            }
            Action::Center => d.reset_position(),
            Action::Focus => {
                if d.focused() {
                    d.command(Command::Release);
                } else {
                    d.focus();
                }
            }
            Action::Key(k) => {
                let step = d.key(k, &self.keys.map);
                self.receive(step, key, d.runtime());
            }
            other => {
                d.focus();
                let step = d.command(Command::Close);
                self.receive(step, None, d.runtime());
                return Some(other);
            }
        }
        None
    }

    fn mouse(&mut self, d: &mut Dialog<Reply>, e: event::MouseEvent) -> Step<Reply> {
        let (x, y) = (e.column, e.row);
        match e.kind {
            MouseEventKind::Down(MouseButton::Left) => return d.click(x, y),
            MouseEventKind::Drag(MouseButton::Left) => d.drag(x, y),
            MouseEventKind::Up(MouseButton::Left) => d.release(),
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let delta = if e.kind == MouseEventKind::ScrollUp {
                    -2
                } else {
                    2
                };
                if e.modifiers.contains(event::KeyModifiers::SHIFT) {
                    d.scroll_at(x, y, 0, delta);
                } else {
                    d.wheel(x, y, delta);
                }
            }
            MouseEventKind::ScrollLeft => {
                d.scroll_at(x, y, 0, -2);
            }
            MouseEventKind::ScrollRight => {
                d.scroll_at(x, y, 0, 2);
            }
            _ => {}
        }
        Step::Handled
    }

    fn show(
        &mut self,
        term: &mut ratatui::DefaultTerminal,
        rt: &mut Runtime,
    ) -> io::Result<Action> {
        let mut d = self.open(rt)?;
        let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
        loop {
            term.draw(|f| {
                project(&mut d, &texts, paint::area(f.area()));
                paint::page(f, self, d.runtime(), Some((&d, &texts)));
            })?;
            match event::read()? {
                Event::Resize(..) | Event::FocusLost => d.release(),
                Event::Mouse(e) => {
                    if !d.spec().modal
                        && e.kind == MouseEventKind::Down(MouseButton::Left)
                        && d.view().is_some_and(|v| v.hit(e.column, e.row).is_none())
                    {
                        if let Some(action) = paint::toolbar_hit(self, d.runtime(), e.column, e.row)
                        {
                            if let Some(next) = self.live_action(action, &mut d, None) {
                                return Ok(next);
                            }
                            continue;
                        }
                    }
                    let step = self.mouse(&mut d, e);
                    self.receive(step, None, d.runtime());
                }
                Event::Key(k) if k.kind != KeyEventKind::Release => {
                    if let Some(next) = self.live_action(controls::action(k), &mut d, Some(k)) {
                        return Ok(next);
                    }
                }
                _ => {}
            }
            if self.outcome.is_some() {
                return Ok(Action::Receipt);
            }
        }
    }

    fn receipt(
        &mut self,
        term: &mut ratatui::DefaultTerminal,
        rt: &mut Runtime,
    ) -> io::Result<Action> {
        loop {
            term.draw(|f| {
                rt.resize(paint::area(f.area()));
                paint::page(f, self, rt, None);
            })?;
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                    event::KeyCode::Char('q') | event::KeyCode::Esc => return Ok(Action::Quit),
                    event::KeyCode::Enter => return Ok(Action::Open),
                    _ => match controls::action(k) {
                        Action::Key(_) | Action::Focus => {}
                        a => return Ok(a),
                    },
                },
                Event::Mouse(e) if e.kind == MouseEventKind::Down(MouseButton::Left) => {
                    if let Some(a) = paint::receipt_hit(self, rt, e.column, e.row) {
                        if a != Action::Focus {
                            return Ok(a);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

struct MouseGuard;
impl Drop for MouseGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), DisableMouseCapture);
    }
}

fn main() -> io::Result<()> {
    let Some(keys) = Controls::parse(std::env::args().skip(1))? else {
        return Ok(());
    };
    let layout = documents::read(LAYOUT, Format::Yaml, &bindings()).map_err(io::Error::other)?;
    let mut host = Host::new(keys, layout)?;
    ratatui::run(|terminal| {
        let _guard = MouseGuard;
        execute!(io::stdout(), EnableMouseCapture)?;
        loop {
            let mut rt = runtime(host.layout.clone());
            let mut change = host.show(terminal, &mut rt)?;
            if change == Action::Receipt {
                change = host.receipt(terminal, &mut rt)?;
            }
            if change == Action::Quit {
                return Ok(());
            }
            host.change(change);
        }
    })
}
