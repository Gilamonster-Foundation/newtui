use super::*;
use newtui::interface::scrollbar::{Axis, Part, Scrollbars, Symbols};

// GUARD: scrollbar_arrows_track_thumb_and_wheel_share_the_painted_coordinates
/// #83. A drag can leave the thumb column, but cannot scroll another block,
/// activate a response on release, or keep moving after release or resize.
#[test]
fn scrollbar_arrows_track_thumb_and_wheel_share_the_painted_coordinates() {
    let mut rt = app(spec());
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let glyphs = Symbols {
        arrows: Some(('▲', '▼')),
        track: '▒',
        thumb: '▓',
    };
    d.set_scrollbars(Scrollbars {
        vertical: Some(glyphs),
        horizontal: None,
    });
    let p = d.project(measure);
    let w = p.blocks[1];
    let x = p.area.x + p.area.width - 1;
    let y = w.area.y;
    assert_eq!(p.scrollbar(1, Axis::Vertical).unwrap().thumb(), y + 1);
    assert_eq!(d.click(x, y + 5), Step::Handled);
    assert_eq!(d.active_block(), 1);
    assert_eq!(d.view().unwrap().blocks[1].row, 1);
    assert_eq!(d.click(x, y), Step::Handled);
    assert!(d.wheel(x, y + 1, 3));
    assert_eq!(d.view().unwrap().blocks[1].row, 3);
    d.click(x, y + 3);
    assert_eq!(d.view().unwrap().blocks[1].row, 23);
    d.click(x, y + 3);
    d.drag(0, y + 3);
    assert_eq!(d.view().unwrap().blocks[1].row, 23);
    d.drag(0, 0);
    assert_eq!(d.project(measure).blocks[1].row, 0);
    d.drag(x + 8, u16::MAX);
    assert_eq!(d.view().unwrap().blocks[1].row, w.last_row);
    d.release();
    d.drag(x, y);
    assert_eq!(d.view().unwrap().blocks[1].row, w.last_row);
    assert_eq!(d.view().unwrap().blocks[0].row, 0);
    d.click(x, y + 4);
    d.resize(area());
    d.project(measure);
    d.drag(x, 0);
    assert_eq!(d.view().unwrap().blocks[1].row, w.last_row);
    d.set_scrollbars(Scrollbars::default());
    assert!(d.project(measure).scrollbar(1, Axis::Vertical).is_none());
    assert_eq!(d.click(x, y), Step::Handled);
    assert_eq!(d.view().unwrap().blocks[1].row, w.last_row);
}

/// #83. A thumb and a resize grip share the right edge. Each must keep its
/// own gesture until release, independently of intermediate redraws.
#[test]
fn corner_drag_is_anchored_and_does_not_scroll_or_confirm() {
    for alignment in [Alignment::Center, Alignment::TopLeft] {
        let mut rt = app(Spec {
            alignment,
            ..spec()
        });
        let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
        let plan = d.project(measure);
        let before = plan.area;
        let grip = plan.grip.unwrap();
        assert_eq!(d.click(grip.x, grip.y), Step::Handled);
        for distance in [1, 2] {
            d.drag(grip.x - distance, grip.y - distance);
            let p = d.project(measure);
            let delta = if alignment == Alignment::Center {
                distance * 2
            } else {
                distance
            };
            assert_eq!(p.area.width, before.width - delta);
            assert_eq!(p.area.height, before.height - delta);
            assert!(p.blocks.iter().all(|w| w.row == 0));
        }
        d.release();
        d.reset_size();
        assert_eq!(d.project(measure).area, before);
        let close = d.view().unwrap().close.unwrap();
        assert_eq!(d.click(close.x, close.y), Step::Closed(Answer::Dismiss));
        assert!(d.project(measure).buttons.is_empty());
        assert_eq!(d.click(close.x, close.y), Step::Handled);
    }
}

/// #83. A non-modal prompt must reclaim focus for a scrollbar press and
/// release it on demand. The background gets only its own wheel events.
#[test]
fn scrollbar_recovers_focus_without_stealing_an_outside_wheel() {
    let mut rt = app(Spec {
        modal: false,
        ..spec()
    });
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    d.set_scrollbars(Scrollbars {
        vertical: Some(Symbols {
            arrows: None,
            track: '|',
            thumb: '#',
        }),
        horizontal: None,
    });
    let p = d.project(measure);
    let bar = p.scrollbar(1, Axis::Vertical).unwrap();
    d.command(Command::Release);
    assert!(!d.focused());
    assert!(!d.wheel(5, 27, 1));
    d.click(bar.area().x, bar.thumb());
    d.drag(1, u16::MAX);
    assert!(d.focused());
    assert_eq!(d.view().unwrap().blocks[1].row, 34);
    d.command(Command::Up);
    d.drag(1, 0);
    assert_eq!(d.view().unwrap().blocks[1].row, 33);
    d.command(Command::PageUp);
    assert_eq!(d.view().unwrap().blocks[1].row, 27);
    d.command(Command::Release);
    d.focus();
    assert!(d.focused());
    d.command(Command::PanRight);
    d.command(Command::PanLeft);
    assert_eq!(d.view().unwrap().blocks[1].column, 0);
}

/// #83. A host can allow movement independently of resizing. The default
/// remains anchored, and the close control always wins on the title row.
#[test]
fn movement_is_opt_in_and_excludes_close_and_body() {
    for draggable in [false, true] {
        let mut rt = app(Spec {
            draggable,
            resizable: false,
            ..spec()
        });
        let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
        let p = d.project(measure);
        let a = p.area;
        let close = p.close.unwrap();
        assert!(p.grip.is_none());
        assert_eq!(p.title_bar.is_some(), draggable);
        assert_eq!(p.hit(close.x, close.y), Some(Hit::Close));
        assert_eq!(
            p.hit(a.x + 2, a.y),
            Some(if draggable {
                Hit::TitleBar
            } else {
                Hit::Surface
            })
        );
        for (x, y) in [(a.x + 2, a.y + 1), (a.x + 2, a.y)] {
            d.click(x, y);
            d.drag(x + 2, y + 1);
            d.release();
            let moved = d.project(measure).area;
            if draggable && y == a.y {
                assert_eq!(
                    moved,
                    Rect {
                        x: a.x + 2,
                        y: a.y + 1,
                        ..a
                    }
                );
            } else {
                assert_eq!(moved, a);
            }
        }
        let c = d.view().unwrap().close.unwrap();
        assert_eq!(d.click(c.x, c.y), Step::Closed(Answer::Dismiss));
    }
}

// GUARD: title_drag_keeps_the_grab_point_and_stays_in_its_owner
/// #83. The grabbed point and the window move together across redraws.
/// An outside release must not reach an underlying control.
#[test]
fn title_drag_keeps_the_grab_point_and_stays_in_its_owner() {
    for placement in [Placement::Screen, Placement::Parent] {
        let mut rt = app(Spec {
            placement,
            draggable: true,
            modal: false,
            ..spec()
        });
        let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
        d.project(measure);
        d.command(Command::Next);
        d.command(Command::Down);
        let p = d.project(measure);
        let (a, bounds) = (p.area, p.bounds);
        let (x, y) = (a.x + 8, a.y);
        d.command(Command::Release);
        assert!(!d.focused());
        assert_eq!(d.click(x, y), Step::Handled);
        assert!(d.focused());
        for (mx, my, left, top) in [
            (x + 3, y + 1, a.x + 3, a.y + 1),
            (x + 4, y + 2, a.x + 4, a.y + 2),
            (0, 0, bounds.x, bounds.y),
            (
                u16::MAX,
                u16::MAX,
                bounds.x + bounds.width - a.width,
                bounds.y + bounds.height - a.height,
            ),
            (x - 2, y - 1, a.x - 2, a.y - 1),
        ] {
            d.drag(mx, my);
            let p = d.project(measure);
            assert_eq!(
                p.area,
                Rect {
                    x: left,
                    y: top,
                    ..a
                }
            );
            assert_eq!(p.blocks[0].row, 1);
            assert_eq!(p.hit(left + 8, top), Some(Hit::TitleBar));
            assert_eq!(d.selected(), Some(1));
        }
        d.release();
        d.drag(0, 0);
        let p = d.project(measure);
        assert_eq!((p.area.x, p.area.y), (a.x - 2, a.y - 1));
        let btn = p.buttons[1].area;
        assert_eq!(d.click(btn.x, btn.y), Step::Completed(Answer::Accept));
    }
}

/// #83. A dragged window follows its parent's origin. A temporarily small
/// grant clips it, then a wider grant restores the chosen displacement.
#[test]
fn moved_dialog_resize_and_reset_preserve_the_expected_origin() {
    let mut rt = app(Spec {
        draggable: true,
        ..spec()
    });
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let a = d.project(measure).area;
    d.click(a.x + 1, a.y);
    d.drag(a.x + 3, a.y + 2);
    d.release();
    let grip = d.project(measure).grip.unwrap();
    d.click(grip.x, grip.y);
    d.drag(grip.x - 3, grip.y - 1);
    let before = d.project(measure).area;
    assert_eq!(
        before,
        Rect {
            x: a.x + 2,
            y: a.y + 2,
            width: a.width - 3,
            height: a.height - 1
        }
    );
    d.drag(u16::MAX, u16::MAX);
    let edge = d.project(measure).area;
    assert_eq!((edge.x, edge.y), (before.x, before.y));
    assert_eq!(edge.x + edge.width, area().x + area().width);
    assert_eq!(edge.y + edge.height, area().y + area().height);
    d.drag(grip.x - 3, grip.y - 1);
    d.release();
    d.project(measure);
    d.click(before.x + 1, before.y);
    d.resize(Rect {
        x: u16::MAX - 4,
        y: u16::MAX - 2,
        ..area()
    });
    d.drag(0, 0);
    let tiny = d.project(measure);
    assert_eq!(tiny.area, tiny.bounds);
    d.resize(Rect {
        x: area().x + 5,
        y: area().y + 3,
        ..area()
    });
    assert_eq!(
        d.project(measure).area,
        Rect {
            x: before.x + 5,
            y: before.y + 3,
            ..before
        }
    );
    d.resize(area());
    d.reset_position();
    let p = d.project(measure);
    assert_eq!(p.area.width, before.width);
    assert_eq!(p.area.x, area().x + (area().width - before.width) / 2);
    d.reset_size();
    assert_eq!(d.project(measure).area, a);
}

/// #83. Wheel deltas act on the hovered block, even when only the end of
/// a long literal line extends past the right edge.
#[test]
fn two_axis_scrolling_is_local_and_wrap_forces_column_zero() {
    let mut rt = app(spec());
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    let p = d.project(measure);
    let (a, b) = (p.blocks[0].area, p.blocks[1].area);
    let end = p.blocks[1].last_column;
    assert!(end > 0);
    assert!(d.scroll_at(b.x, b.y, 2, isize::MAX));
    assert!(d.scroll_at(a.x, a.y, 1, isize::MAX));
    let view = d.project(measure);
    assert_eq!((view.blocks[0].row, view.blocks[0].column), (1, 0));
    assert_eq!((view.blocks[1].row, view.blocks[1].column), (2, end));
    assert!(d.scroll_at(b.x, b.y, 0, isize::MIN));
    let w = d.project(measure).blocks[1];
    assert_eq!((w.row, w.column), (2, 0));
}

/// #83. An overflowing literal block needs a real bottom scrollbar. Dragging
/// it past the responses must keep the same block, row and selection.
#[test]
fn bottom_scrollbar_uses_the_same_gutter_for_input_and_paint() {
    let mut rt = app(spec());
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    assert!(d.project(measure).scrollbar(1, Axis::Horizontal).is_none());
    let symbols = Symbols {
        arrows: Some(('<', '>')),
        track: '-',
        thumb: '#',
    };
    d.set_scrollbars(Scrollbars {
        horizontal: Some(symbols),
        vertical: Some(symbols),
    });
    let p = d.project(measure);
    assert!(p.scrollbar(0, Axis::Horizontal).is_none());
    let w = p.blocks[1];
    let b = p.scrollbar(1, Axis::Horizontal).unwrap();
    let r = b.area();
    let end = r.x + r.width - 1;
    assert_eq!(r.y, w.area.y + w.area.height);
    assert_eq!(w.area.height, 6);
    assert!(r.y < p.buttons[0].area.y);
    assert_eq!(
        p.hit(b.thumb(), r.y),
        Some(Hit::Scrollbar(1, Axis::Horizontal, Part::Thumb))
    );
    assert_eq!(p.hit(end + 1, r.y), Some(Hit::Surface));
    d.click(end, r.y);
    assert_eq!(d.active_block(), 1);
    assert!(d.wheel(end, r.y, 2));
    assert_eq!(d.view().unwrap().blocks[1].column, 3);
    d.click(r.x, r.y);
    assert_eq!(d.view().unwrap().blocks[1].column, 2);
    d.click(b.thumb(), r.y);
    assert_eq!(d.view().unwrap().blocks[1].column, 0);
    d.click(b.thumb(), r.y);
    d.drag(u16::MAX, u16::MAX);
    let w = d.project(measure).blocks[1];
    assert_eq!((w.row, w.column), (0, w.last_column));
    d.drag(0, 0);
    d.release();
    d.drag(end, r.y);
    assert_eq!(d.project(measure).blocks[1].column, 0);
    assert_eq!(d.selected(), Some(0));
    let p = d.project(|_, width| (width.into(), 40));
    assert!(p.scrollbar(1, Axis::Horizontal).is_none());
    assert_eq!(p.blocks[1].area, w.area);
}

/// #83. A short dialog must always leave a content row before spending
/// space on a bar. A following block must keep its own input and text.
#[test]
fn bottom_gutters_do_not_cover_text_or_responses_on_resize() {
    let mut spec = spec();
    spec.blocks[0].wrap = false;
    let mut rt = app(spec);
    let mut d = Dialog::open(&mut rt, target(), answer).unwrap();
    d.set_scrollbars(Scrollbars {
        vertical: None,
        horizontal: Some(Symbols {
            arrows: None,
            track: '-',
            thumb: '#',
        }),
    });
    for height in 0..=17 {
        d.resize(Rect { height, ..area() });
        let p = d.project(measure);
        let mut bound = p.area.y;
        for (i, w) in p.blocks.iter().enumerate() {
            assert!(w.area.y >= bound);
            bound = w.area.y + w.area.height;
            if height >= 5 {
                assert!(w.area.height > 0);
            }
            if let Some(bar) = p.scrollbar(i, Axis::Horizontal) {
                assert!(w.area.height > 0);
                assert_eq!(bar.area().y, bound);
                assert_eq!(
                    p.hit(bar.thumb(), bound),
                    Some(Hit::Scrollbar(i, Axis::Horizontal, Part::Thumb))
                );
                bound += 1;
            } else {
                assert!(w.area.height <= 1);
            }
        }
        if let Some(button) = p.buttons.first() {
            assert!(bound <= button.area.y);
        }
    }
}
