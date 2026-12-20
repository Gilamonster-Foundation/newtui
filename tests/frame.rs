//! A vertical frame shares a single projection between drawing and hit testing.
use newtui::interface::{Pin, Slot};
use newtui::layout::{
    frame::{Anchor, Editor, Frame},
    Rect,
};

fn area(h: u16) -> Rect {
    Rect {
        x: 3,
        y: 7,
        width: 42,
        height: h,
    }
}
fn fixture() -> Frame {
    Frame {
        banner: 4,
        pin: Pin::OnReach,
        body: Some(200),
        accessory: 1,
        editor: Some(Editor {
            rows: 2,
            max_rows: 3,
            cursor: 1,
        }),
    }
}

#[test]
fn scroll_to_pin_and_back_without_dropping_a_body_row() {
    for pin in [Pin::OnReach, Pin::Scroll] {
        let f = Frame { pin, ..fixture() };
        let positions = (0..9)
            .map(|n| f.project(area(24), Anchor::Flow(n)))
            .collect::<Vec<_>>();
        for (n, p) in positions.iter().enumerate().rev() {
            assert_eq!(p, &f.project(area(24), Anchor::Flow(n)));
            let pinned = pin == Pin::OnReach && n != 0;
            assert_eq!(p.compact, pinned);
            let offset = if pinned { n - 1 } else { n.saturating_sub(4) };
            assert_eq!(p.body.rows.start, offset);
            assert_eq!(p.banner.rows, if pinned { 0..1 } else { n.min(4)..4 });
            assert_eq!(p.body.area.y, 7 + p.banner.area.height);
            assert_eq!(p.body.rows.len(), usize::from(p.body.area.height));
            if n != 0 {
                let prior = &positions[n - 1].body.rows;
                assert!(p.body.rows.start - prior.start <= 1);
                assert!(p.body.rows.start <= prior.end);
            }
            assert_eq!(p.hit(3, p.body.area.y), Some((Slot::Body, offset)));
            assert_eq!(p.hit(2, p.body.area.y), None);
            assert_eq!(p.hit(45, p.body.area.y), None);
            assert_eq!(p.hit(3, 31), None);
        }
    }
}

#[test]
fn grant_the_balance_to_the_body_and_track_a_reflowed_anchor() {
    let mut f = fixture();
    assert_eq!(f.project(area(24), Anchor::Body(28)).body.area.height, 20);
    f.accessory = 0;
    assert_eq!(f.project(area(24), Anchor::Body(28)).body.area.height, 21);
    f.pin = Pin::Scroll;
    assert_eq!(f.project(area(24), Anchor::Body(28)).body.area.height, 22);
    f.editor = Some(Editor {
        rows: 80,
        max_rows: 3,
        cursor: 44,
    });
    for (height, plan) in [(24, 6), (8, 3), (3, 40), (24, 0)] {
        f.accessory = plan;
        let p = f.project(area(height), Anchor::Body(28));
        assert_eq!(p.body.rows.start, 28);
        assert!(p.editor.rows.contains(&44));
        assert_eq!(p.editor.area.y + p.editor.area.height, 7 + height);
        assert_eq!(
            p.accessory.area.y + p.accessory.area.height,
            p.editor.area.y
        );
        assert_eq!(p.hit(3, 7 + height - 1), Some((Slot::Footer, 44)));
    }
    assert_eq!(f.project(area(24), Anchor::Tail).body.rows, 179..200);
    f.body = Some(4);
    let p = f.project(area(24), Anchor::Tail);
    assert_eq!(p.banner.area.height, 4);
    assert!(!p.compact);
    assert_eq!(p.body.rows, 0..4);
}

#[test]
fn empty_absent_and_oversized_requests_never_overlap() {
    for height in 0..=30 {
        for width in [0, 1, 72, u16::MAX] {
            for pin in [Pin::OnReach, Pin::Scroll] {
                for mask in 0..16 {
                    let mut f = Frame {
                        pin,
                        ..Frame::default()
                    };
                    if mask & 1 != 0 {
                        f.banner = usize::MAX;
                    }
                    if mask & 2 != 0 {
                        f.body = Some(usize::MAX);
                    }
                    if mask & 4 != 0 {
                        f.accessory = usize::MAX;
                    }
                    if mask & 8 != 0 {
                        f.editor = Some(Editor {
                            rows: usize::MAX,
                            max_rows: u16::MAX,
                            cursor: usize::MAX,
                        });
                    }
                    for anchor in [
                        Anchor::Tail,
                        Anchor::Flow(0),
                        Anchor::Flow(usize::MAX),
                        Anchor::Body(usize::MAX),
                    ] {
                        let rect = Rect {
                            x: 7,
                            y: u16::MAX - 23,
                            width,
                            height,
                        };
                        let p = f.project(rect, anchor);
                        let mut y = rect.y;
                        for r in [&p.banner, &p.body, &p.accessory, &p.editor] {
                            assert!(r.area.y >= y);
                            assert!(r.area.height <= height.min(23));
                            y = r.area.y + r.area.height;
                            assert!(r.rows.len() <= usize::from(r.area.height));
                            if r.area.height == 0 || width == 0 {
                                assert!(r.rows.is_empty());
                            }
                            assert!(r.area.x + r.area.width >= 7);
                        }
                        if width == 0 || height == 0 {
                            assert!(p.hit(rect.x, rect.y).is_none());
                        }
                        if width > 0 && height >= 1 && f.editor.is_some() {
                            assert!(p.editor.area.height > 0);
                        }
                        if width > 0 && height >= 2 && f.body.is_some() {
                            assert!(p.body.area.height > 0);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn compact_status_precedes_extras_and_scroll_only_hides_on_overflow() {
    let f = fixture();
    let heights = |h| {
        let p = f.project(area(h), Anchor::Flow(0));
        [
            p.banner.area.height,
            p.body.area.height,
            p.accessory.area.height,
            p.editor.area.height,
        ]
    };
    assert_eq!(heights(1), [0, 0, 0, 1]);
    assert_eq!(heights(2), [0, 1, 0, 1]);
    assert_eq!(heights(3), [1, 1, 0, 1]);
    assert_eq!(heights(4), [1, 1, 1, 1]);
    assert_eq!(heights(5), [1, 1, 1, 2]);
    assert_eq!(heights(8), [4, 1, 1, 2]);
    let filter = Frame {
        editor: Some(Editor {
            rows: 0,
            max_rows: 1,
            cursor: 0,
        }),
        body: Some(2),
        ..Frame::default()
    };
    let p = filter.project(area(6), Anchor::Tail);
    assert_eq!(p.hit(3, 12), Some((Slot::Footer, 0)));
    assert_eq!(p.hit(3, 7), Some((Slot::Body, 0)));
    assert_eq!(p.hit(3, 10), None);
    let empty = Frame::default().project(area(10), Anchor::Tail);
    assert_eq!(empty.hit(3, 7), None);
}
