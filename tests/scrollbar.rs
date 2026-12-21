//! #83. Drawing and pointer input use the same gutter on either axis.
use newtui::{
    interface::scrollbar::{Axis, Part, Scrollbar, Symbols},
    layout::Rect,
};

const GLYPHS: Symbols = Symbols {
    arrows: Some(('^', 'v')),
    track: '|',
    thumb: '#',
};

fn area(rows: u16) -> Rect {
    Rect {
        x: 80,
        y: 7,
        width: 1,
        height: rows,
    }
}

#[test]
fn spill_style_rounds_to_the_nearest_cell_and_leaves_arrows_clickable() {
    let bar = Scrollbar::new(Axis::Vertical, area(8), 1, 2, GLYPHS).unwrap();
    assert_eq!(
        (6..16)
            .filter_map(|y| bar.hit(80, y))
            .map(|p| GLYPHS.glyph(p))
            .collect::<String>(),
        "^|||#||v"
    );
    assert_eq!(bar.hit(79, 9), None);
    assert_eq!(bar.hit(80, 7), Some(Part::Backward));
    assert_eq!(bar.hit(80, 14), Some(Part::Forward));
    assert_eq!(bar.seek(80, 7), 0);
    assert_eq!(bar.seek(80, 14), 2);
    assert_eq!(bar.seek(80, 10), 1);
    assert_eq!(bar.seek(80, bar.thumb()), 1);
}

#[test]
fn headless_geometry_is_total_even_at_tiny_heights_and_huge_offsets() {
    assert_eq!(Scrollbar::new(Axis::Vertical, area(0), 0, 1, GLYPHS), None);
    assert_eq!(Scrollbar::new(Axis::Vertical, area(4), 0, 0, GLYPHS), None);
    for height in 1..=18 {
        for arrows in [None, GLYPHS.arrows] {
            let symbols = Symbols { arrows, ..GLYPHS };
            for last in [1, 6, 31, usize::MAX] {
                for row in [0, last / 2, last, usize::MAX] {
                    let bar =
                        Scrollbar::new(Axis::Vertical, area(height), row, last, symbols).unwrap();
                    assert_eq!(bar.hit(80, bar.thumb()), Some(Part::Thumb));
                    assert_eq!(bar.seek(80, bar.thumb()), row.min(last));
                    assert_eq!(bar.seek(80, 0), 0);
                    assert_eq!(bar.seek(80, u16::MAX), last);
                    assert_eq!(
                        bar.hit(80, 7) == Some(Part::Backward),
                        height >= 4 && arrows.is_some()
                    );
                    let seeks: Vec<_> = (0..height + 10).map(|y| bar.seek(80, y)).collect();
                    assert!(seeks.windows(2).all(|p| p[0] <= p[1]));
                }
            }
        }
    }
}

/// #83. An overflow-clipped scrollbar must honor the same half-open edges
/// as all other terminal rectangles, even outside a dialog projection.
#[test]
fn no_scrollbar_cell_can_wrap_past_the_coordinate_limit() {
    let max = u16::MAX;
    for (x, y) in [(max, 0), (0, max)] {
        assert!(Scrollbar::new(Axis::Vertical, Rect { x, y, ..area(3) }, 0, 7, GLYPHS).is_none());
    }
    let bar = Scrollbar::new(
        Axis::Vertical,
        Rect {
            y: max - 2,
            ..area(7)
        },
        7,
        7,
        GLYPHS,
    )
    .unwrap();
    assert_eq!(bar.area().height, 2);
    assert_eq!(bar.thumb(), max - 1);
    assert_eq!(bar.hit(80, max), None);
}

/// #83. A bottom track uses absolute x coordinates for both paint and drag.
/// A short drag must be perceptible even for a few hidden columns.
#[test]
fn horizontal_gutter_maps_columns_including_small_overflows() {
    let symbols = Symbols {
        arrows: Some(('<', '>')),
        ..GLYPHS
    };
    let band = Rect {
        x: 8,
        y: 11,
        width: 85,
        height: 2,
    };
    let bar = Scrollbar::new(Axis::Horizontal, band, 0, 3, symbols).unwrap();
    assert_eq!(bar.area(), Rect { height: 1, ..band });
    assert_eq!(bar.hit(8, 11), Some(Part::Backward));
    assert_eq!(bar.hit(9, 11), Some(Part::Thumb));
    assert_eq!(bar.hit(10, 11), Some(Part::Track));
    assert_eq!(bar.hit(92, 11), Some(Part::Forward));
    assert_eq!(bar.hit(9, 12), None);
    assert_eq!(bar.hit(7, 11), None);
    assert_eq!(bar.hit(93, 11), None);
    assert_eq!(bar.seek(9, 0), 0);
    assert_eq!(bar.drag_to(10, 12), 1);
    assert_eq!(bar.seek(91, 0), 3);
    let end = Scrollbar::new(
        Axis::Horizontal,
        Rect {
            x: u16::MAX - 2,
            ..band
        },
        7,
        7,
        symbols,
    )
    .unwrap();
    assert_eq!(end.thumb(), u16::MAX - 1);
    assert_eq!(end.hit(u16::MAX, 11), None);
    assert_eq!(end.hit(u16::MAX - 2, 11), Some(Part::Track));
    assert_eq!(end.seek(0, u16::MAX), 0);
    assert!(Scrollbar::new(Axis::Horizontal, band, 0, 0, symbols).is_none());
}
