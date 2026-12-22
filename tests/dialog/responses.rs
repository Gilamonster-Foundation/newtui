use super::*;
use newtui::interface::{dialog::ResponseLayout, scrollbar::Axis};

fn choices(count: usize) -> Spec {
    let mut desc = spec();
    desc.responses = (0..count)
        .map(|i| Response {
            label: format!("Save this change for session {i}"),
            value: i.to_string(),
        })
        .collect();
    desc
}

fn resolve(s: &str) -> Option<usize> {
    Some(if s == "cancel" {
        usize::MAX
    } else {
        s.parse().ok()?
    })
}

/// #87. A 95-cell dialog clipped its four responses even with room below
/// the question. A host can now keep the complete labels in a single column.
#[test]
fn automatic_responses_reflow_without_changing_the_answer() {
    let mut rt = app(choices(4));
    let mut d = Dialog::open(&mut rt, target(), resolve).unwrap();
    d.resize_to(95, 16);
    d.resize(Rect {
        width: 140,
        ..area()
    });
    assert_eq!(d.project(measure).response_axis(), Axis::Horizontal);
    d.command(Command::Next);
    d.set_response_layout(ResponseLayout::Auto { min_width: 33 });
    assert!(d.view().is_none());
    let p = d.project(measure);
    assert_eq!(p.response_axis(), Axis::Vertical);
    assert_eq!(p.response_rows(), 4);
    assert_eq!(p.buttons.len(), 4);
    assert!(p.response_page().is_none());
    for (i, b) in p.buttons.iter().enumerate() {
        assert_eq!(b.index, i);
        assert_eq!(b.area.width, 93);
        assert_eq!(p.hit(b.area.x, b.area.y), Some(Hit::Response(i)));
        assert!(p
            .blocks
            .iter()
            .all(|w| w.area.y + w.area.height <= b.area.y));
        assert_ne!(b.area.y, p.grip.unwrap().y);
    }
    d.resize_to(134, 16);
    assert_eq!(d.project(measure).response_axis(), Axis::Horizontal);
    assert_eq!(d.selected(), Some(1));
    assert_eq!(d.command(Command::Accept), Step::Completed(1));
}

#[test]
fn paging_a_short_column_is_not_a_decision() {
    let mut rt = app(choices(17));
    let mut d = Dialog::open(&mut rt, target(), resolve).unwrap();
    d.set_response_layout(ResponseLayout::Vertical);
    d.resize_to(35, 10);
    let p = d.project(measure);
    assert_eq!(p.response_rows(), 4);
    let nav = p.response_page().unwrap();
    assert_eq!(nav.total, 17);
    assert!(nav.previous.is_none());
    let next = nav.next.unwrap();
    assert_eq!(next.index, 4);
    assert_eq!(d.click(next.area.x, next.area.y), Step::Handled);
    assert_eq!(d.selected(), Some(4));
    let back = d.view().unwrap().response_page().unwrap().previous.unwrap();
    assert_eq!(d.click(back.area.x, back.area.y), Step::Handled);
    assert_eq!(d.selected(), Some(3));
    for _ in 3..16 {
        assert_eq!(d.command(Command::Next), Step::Handled);
    }
    let p = d.view().unwrap();
    assert!(p.response_page().unwrap().next.is_none());
    let last = p.buttons.last().unwrap();
    assert_eq!(last.index, 16);
    let hit = last.area;
    assert_eq!(d.click(hit.x, hit.y), Step::Completed(16));
}

#[test]
fn resize_and_page_targets_never_overlap_the_body_or_submit_a_response() {
    let mut rt = app(choices(9));
    let mut d = Dialog::open(&mut rt, target(), resolve).unwrap();
    d.resize_to(16, 9);
    let plain = d.project(measure);
    assert_eq!(plain.buttons.len(), 1);
    assert!(plain.response_page().is_none());
    for layout in [
        ResponseLayout::Horizontal,
        ResponseLayout::Vertical,
        ResponseLayout::Auto { min_width: 0 },
        ResponseLayout::Auto {
            min_width: u16::MAX,
        },
    ] {
        d.set_response_layout(layout);
        for width in [0, 1, 7, 8, 9, 10, 19, 32, 80, 200] {
            for height in [0, 1, 3, 4, 5, 6, 8, 12, 24] {
                d.resize(Rect {
                    width,
                    height,
                    ..area()
                });
                d.resize_to(200, 32);
                let before = d.selected();
                let p = d.project(measure);
                if width < 8 || height < 4 {
                    assert!(p.buttons.is_empty());
                    assert!(p.response_page().is_none());
                } else {
                    assert!(p.buttons.iter().any(|b| Some(b.index) == before));
                    for b in &p.buttons {
                        assert_eq!(p.hit(b.area.x, b.area.y), Some(Hit::Response(b.index)));
                        assert!(p
                            .blocks
                            .iter()
                            .all(|w| w.area.y + w.area.height <= b.area.y));
                    }
                    if let Some(page) = p.response_page() {
                        for jump in [page.previous, page.next].into_iter().flatten() {
                            let cell = jump.area;
                            assert_eq!(p.hit(cell.x, cell.y), Some(Hit::Surface));
                            assert_eq!(page.target(cell.x, cell.y), Some(jump.index));
                            assert_eq!(
                                page.target(cell.x + cell.width - 1, cell.y),
                                Some(jump.index)
                            );
                        }
                    }
                }
                assert_eq!(d.selected(), before);
                assert_eq!(d.command(Command::Next), Step::Handled);
            }
        }
    }
}
