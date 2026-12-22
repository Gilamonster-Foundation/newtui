//! #83. The same target must own both keyboard and pointer dispatch.
#[path = "dialog/responses.rs"]
mod responses;
use newtui::{
    components::accordion::Item,
    interface::{
        dialog::{
            Alignment, Block, Command, Dialog, Dimension, Format, Hit, Placement, Response, Spec,
            Step,
        },
        runtime::{Effect, Entry, Inputs, Runtime},
        Address, Bindings, Definition, Node, Policy, Slot, Source,
    },
    layout::Rect,
    Key, Keymap,
};

#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Defer,
    Accept,
    Dismiss,
}

fn answer(token: &str) -> Option<Answer> {
    match token {
        "later" => Some(Answer::Defer),
        "apply" => Some(Answer::Accept),
        "cancel" => Some(Answer::Dismiss),
        _ => None,
    }
}

fn spec() -> Spec {
    let text = |source: &str, format, wrap, max_rows| Block {
        source: source.into(),
        format,
        wrap,
        scroll: true,
        max_rows,
        max_columns: 88,
    };
    Spec {
        placement: Placement::Screen,
        modal: true,
        alignment: Alignment::Center,
        draggable: false,
        resizable: true,
        title: "A host prompt".into(),
        width: Dimension::Percent(75),
        height: Dimension::Cells(15),
        blocks: vec![
            text("question", Format::Markdown, true, 4),
            text("body", Format::Preformatted, false, 6),
        ],
        responses: vec![
            Response {
                label: "Later".into(),
                value: "later".into(),
            },
            Response {
                label: "Confirm".into(),
                value: "apply".into(),
            },
        ],
        on_close: "cancel".into(),
    }
}

fn area() -> Rect {
    Rect {
        x: 5,
        y: 3,
        width: 80,
        height: 25,
    }
}

fn target() -> Address {
    Address::node("activity").occurrence("preview")
}

fn inputs() -> Inputs {
    let mut input = Inputs::default();
    input.entries.insert(
        "jobs".into(),
        vec![Entry::Activity(
            Item::new("preview", "Review", "")
                .active(true)
                .child("body", 20),
        )],
    );
    input
}

fn app(spec: Spec) -> Runtime {
    let layout = Definition::new(Node::frame(
        "session",
        [
            Node::accordion(
                "activity",
                "jobs",
                Policy {
                    window_percent: 100,
                    ..Policy::default()
                },
            )
            .at(Slot::Body)
            .with_dialog(spec),
            Node::input("draft", "editor", 2).at(Slot::Footer),
        ],
    ))
    .bind(&Bindings::from([
        ("jobs", Source::Entries),
        ("editor", Source::Editor),
        ("question", Source::Host),
        ("body", Source::Host),
    ]))
    .unwrap();
    let mut rt = Runtime::new(layout, "draft");
    rt.refresh(&inputs(), area()).unwrap();
    rt
}

fn measure(_: &Block, _: u16) -> (usize, usize) {
    (130, 40)
}

#[test]
fn modal_blocks_underlying_events_and_returns_one_nonclone_host_value() {
    let mut rt = app(spec());
    let before = rt.snapshot();
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    d.project(measure);
    assert_eq!(d.key(Key::Char('x'), &Command::bindings()), Step::Handled);
    assert_eq!(d.click(5, 27), Step::Handled);
    assert_eq!(d.command(Command::Release), Step::Handled);
    assert!(d.focused());
    assert_eq!(d.runtime().snapshot(), before);
    assert_eq!(d.command(Command::Next), Step::Handled);
    assert_eq!(d.command(Command::Accept), Step::Completed(Answer::Accept));
    assert_eq!(d.command(Command::Close), Step::Handled);
    assert_eq!(d.click(5, 27), Step::Handled);
    drop(d);
    assert_eq!(rt.snapshot(), before);
}

#[test]
fn nonmodal_click_visits_the_editor_and_return_click_completes() {
    let mut rt = app(Spec {
        modal: false,
        ..spec()
    });
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let plan = d.project(measure);
    let accept = plan.buttons[1].area;
    assert!(matches!(d.click(5,27),Step::Background(i) if matches!(i.effect,Effect::Pointer{..})));
    assert!(!d.focused());
    assert!(
        matches!(d.key(Key::Char('d'), &Command::bindings()),Step::Background(i) if i.effect==Effect::Edit(Key::Char('d')))
    );
    assert_eq!(d.click(accept.x, accept.y), Step::Completed(Answer::Accept));
}

#[test]
fn custom_keys_replace_default_bindings_and_dismissal_is_distinct() {
    let mut rt = app(spec());
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    d.project(measure);
    let keys = Keymap::from([(Key::Char('q'), Command::Close)]);
    assert_eq!(d.key(Key::Esc, &keys), Step::Handled);
    assert_eq!(d.key(Key::Enter, &keys), Step::Handled);
    assert_eq!(d.key(Key::Char('q'), &keys), Step::Closed(Answer::Dismiss));
}

#[test]
fn parent_geometry_uses_only_visible_child_rows_and_resizes_with_the_leaf() {
    let mut rt = app(Spec {
        placement: Placement::Parent,
        ..spec()
    });
    let parent = rt.region("activity").unwrap().region.area;
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let plan = d.project(measure);
    assert_eq!(plan.bounds.y, parent.y + 1);
    assert_eq!(plan.bounds.height, 20);
    assert_eq!(
        plan.area,
        Rect {
            x: 15,
            y: parent.y + 3,
            width: 60,
            height: 15
        }
    );
    let grip = plan.grip.unwrap();
    assert_eq!(plan.hit(grip.x, grip.y), Some(Hit::Resize));
    d.resize_to(40, 8);
    assert_eq!(d.project(measure).area.width, 40);
    d.resize(Rect {
        x: 1,
        y: 2,
        width: 18,
        height: 6,
    });
    assert!(d.view().is_none());
    let plan = d.project(measure);
    assert!(plan.area.width <= 18 && plan.area.height <= 4);
    d.resize(area());
    assert_eq!(d.project(measure).area.width, 40);
}

#[test]
fn independent_block_offsets_follow_scroll_and_clamp_to_new_measurements() {
    let mut rt = app(spec());
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    d.project(measure);
    d.command(Command::Down);
    d.command(Command::PanRight);
    d.command(Command::NextBlock);
    d.command(Command::PageDown);
    d.command(Command::PanRight);
    let blocks = &d.project(measure).blocks;
    assert_eq!((blocks[0].row, blocks[0].column), (1, 0));
    assert_eq!((blocks[1].row, blocks[1].column), (6, 1));
    let second = blocks[1].area;
    d.wheel(second.x, second.y, -1);
    assert_eq!(d.project(measure).blocks[1].row, 5);
    assert!(d
        .project(|_, _| (1, 1))
        .blocks
        .iter()
        .all(|b| b.row == 0 && b.column == 0));
}

#[test]
fn a_tiny_window_cannot_complete_an_invisible_choice_but_escape_still_works() {
    for width in 0..10 {
        for height in 0..6 {
            let mut rt = app(spec());
            let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
            d.resize(Rect {
                x: 5,
                y: 4,
                width,
                height,
            });
            let p = d.project(measure);
            if p.buttons.is_empty() {
                assert_eq!(d.command(Command::Accept), Step::Handled);
                assert!(d.focused());
                assert_eq!(d.command(Command::Close), Step::Closed(Answer::Dismiss));
            }
        }
    }
}

#[test]
fn every_visible_hit_is_in_bounds_for_small_offset_and_extreme_screens() {
    let mut rt = app(spec());
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    for width in [0, 1, 2, 4, 8, 12, 32, 80, 151, u16::MAX] {
        for height in [0, 1, 2, 3, 4, 5, 7, 19, u16::MAX] {
            for (x, y) in [
                (0, 0),
                (9, 6),
                (u16::MAX - 7, u16::MAX - 6),
                (u16::MAX, u16::MAX),
            ] {
                let screen = Rect {
                    x,
                    y,
                    width,
                    height,
                };
                d.resize(screen);
                let p = d.project(|_, _| (usize::MAX, usize::MAX));
                let contains = |a: Rect, b: Rect| {
                    assert!(b.x >= a.x && b.y >= a.y);
                    assert!(b.x + b.width <= a.x + a.width && b.y + b.height <= a.y + a.height);
                };
                contains(p.bounds, p.area);
                for (i, w) in p.blocks.iter().enumerate() {
                    contains(p.area, w.area);
                    if w.area.width > 0 && w.area.height > 0 {
                        assert_eq!(p.hit(w.area.x, w.area.y), Some(Hit::Block(i)));
                    }
                }
                for b in &p.buttons {
                    contains(p.area, b.area);
                    assert_eq!(p.hit(b.area.x, b.area.y), Some(Hit::Response(b.index)));
                }
                for (r, hit) in [(p.close, Hit::Close), (p.grip, Hit::Resize)] {
                    if let Some(r) = r {
                        contains(p.area, r);
                        assert_eq!(p.hit(r.x, r.y), Some(hit));
                    }
                }
                assert_eq!(p.hit(p.area.x + p.area.width, p.area.y), None);
            }
        }
    }
}

#[test]
fn missing_or_replaced_data_keeps_the_modal_from_falling_through() {
    let mut rt = app(Spec {
        placement: Placement::Parent,
        ..spec()
    });
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let b = d.project(measure).buttons[1].area;
    d.refresh(&Inputs::default(), area()).unwrap();
    assert_eq!(d.click(b.x, b.y), Step::Handled);
    let p = d.project(measure);
    assert_eq!(p.area.height, 0);
    assert_eq!(d.command(Command::Accept), Step::Handled);
    assert_eq!(d.click(b.x, b.y), Step::Handled);
    assert_eq!(d.command(Command::Close), Step::Closed(Answer::Dismiss));
}

#[test]
fn unknown_results_or_targets_do_not_start_a_session() {
    let mut rt = app(spec());
    let prior = rt.snapshot();
    for key in ["cancel", "apply"] {
        assert!(Dialog::open(&mut rt, target(), |token| if token == key {
            None
        } else {
            answer(token)
        })
        .is_err());
    }
    for address in [
        Address::node("absent"),
        Address::node("draft"),
        Address::node("activity").occurrence("gone"),
    ] {
        assert!(Dialog::open(&mut rt, address, answer).is_err());
    }
    assert_eq!(rt.snapshot(), prior);
}

#[test]
fn static_blocks_clip_and_narrow_buttons_page_without_losing_identity() {
    let mut desc = spec();
    desc.resizable = false;
    desc.alignment = Alignment::TopLeft;
    desc.blocks[0].scroll = false;
    desc.blocks[0].max_columns = 9;
    let mut rt = app(desc);
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    d.resize(Rect {
        x: 2,
        y: 2,
        width: 23,
        height: 10,
    });
    d.resize_to(8, 4);
    let p = d.project(measure);
    assert_eq!((p.area.x, p.area.y, p.area.width), (2, 2, 17));
    assert_eq!(p.buttons.len(), 1);
    assert!(p.grip.is_none());
    let block = p.blocks[0].area;
    assert_eq!(block.width, 9);
    assert!(d.wheel(block.x, block.y, 30));
    assert_eq!(d.view().unwrap().blocks[0].row, 0);
    d.command(Command::Previous);
    let button = d.project(measure).buttons[0];
    assert_eq!(button.index, 1);
    assert_eq!(
        d.click(button.area.x, button.area.y),
        Step::Completed(Answer::Accept)
    );
}

#[test]
fn a_close_only_dialog_exposes_no_implicit_response() {
    let mut rt = app(Spec {
        responses: vec![],
        modal: false,
        ..spec()
    });
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let close = d.project(measure).close.unwrap();
    assert_eq!(d.selected(), None);
    assert!(!d.wheel(0, 0, 1));
    d.command(Command::Release);
    assert!(!d.focused());
    d.focus();
    assert_eq!(d.command(Command::Accept), Step::Handled);
    assert_eq!(d.click(close.x, close.y), Step::Closed(Answer::Dismiss));
}

#[path = "dialog/pointer.rs"]
mod pointer;

/// #83. Reusing a row ID for a different interactive source must never
/// apply an earlier prompt to the new child, even when the slot still fits.
#[test]
fn a_replaced_child_cannot_inherit_an_active_prompt() {
    for placement in [Placement::Parent, Placement::Screen] {
        let mut rt = app(Spec {
            placement,
            ..spec()
        });
        let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
        let b = d.project(measure).buttons[1].area;
        let mut next = inputs();
        next.entries.insert(
            "jobs".into(),
            vec![Entry::Activity(
                Item::new("preview", "Different table", "")
                    .active(true)
                    .child("other", 20),
            )],
        );
        d.refresh(&next, area()).unwrap();
        assert!(d.project(measure).buttons.is_empty());
        assert_eq!(d.click(b.x, b.y), Step::Handled);
        assert_eq!(d.command(Command::Accept), Step::Handled);
        assert_eq!(d.command(Command::Close), Step::Closed(Answer::Dismiss));
    }
}
