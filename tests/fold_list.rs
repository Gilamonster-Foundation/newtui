use newtui::components::fold_list::{thumb, BarCell, FoldLimits, FoldList, FoldRow, FoldState};
use newtui::{properties, Component, Explorer, Fingerprint, Flow, Key, View};

fn limits(height: usize, window: usize, preview: usize) -> FoldLimits {
    FoldLimits {
        height,
        window,
        preview,
    }
}

fn body_rows(list: &FoldList, item: usize) -> Vec<usize> {
    list.layout()
        .into_iter()
        .filter_map(|row| match row {
            FoldRow::Body { item: at, line, .. } if at == item => Some(line),
            _ => None,
        })
        .collect()
}

// GUARD: an_expanded_frame_never_shows_more_than_its_window — tests/mutations.rs must show it red.
#[test]
fn an_expanded_frame_never_shows_more_than_its_window() {
    let mut list = FoldList::new([40], limits(12, 5, 2));
    assert_eq!(list.state(0), Some(FoldState::Collapsed));
    assert_eq!(body_rows(&list, 0), [0, 1], "a collapsed frame previews");
    assert_eq!(list.handle(Key::Enter), Flow::Stay);
    assert_eq!(list.state(0), Some(FoldState::Expanded));
    assert_eq!(body_rows(&list, 0), [0, 1, 2, 3, 4]);
    assert_eq!(list.layout().len(), 6, "one header and a five-row window");
    // The viewport, not only the window, bounds a frame: a twelve-row request
    // inside a four-row list leaves the header and three body rows.
    list.resize(limits(4, 12, 2));
    assert_eq!(body_rows(&list, 0), [0, 1, 2]);
    assert_eq!(list.layout().len(), 4);
}

// GUARD: arrows_scroll_an_expanded_frame_before_leaving_it — tests/mutations.rs must show it red.
#[test]
fn arrows_scroll_an_expanded_frame_before_leaving_it() {
    let mut list = FoldList::new([8, 8], limits(20, 5, 2));
    list.handle(Key::Right);
    for expected in [1, 2, 3] {
        list.handle(Key::Down);
        assert_eq!(list.selected(), Some(0));
        assert_eq!(list.window(0), Some(expected..expected + 5));
    }
    // The window is at its end, so the same key now moves on.
    list.handle(Key::Down);
    assert_eq!(list.selected(), Some(1));
    assert_eq!(
        list.window(0),
        Some(3..8),
        "leaving keeps the reading position"
    );
    list.handle(Key::Up);
    assert_eq!(list.selected(), Some(0));
    list.handle(Key::Home);
    assert_eq!(
        (list.selected(), list.window(0)),
        (Some(0), Some(0..5)),
        "Home rewinds the window before it leaves the frame"
    );
    list.handle(Key::End);
    assert_eq!((list.selected(), list.window(0)), (Some(0), Some(3..8)));
    list.handle(Key::End);
    assert_eq!(list.selected(), Some(1));
    list.handle(Key::BackTab);
    list.handle(Key::PageUp);
    assert_eq!((list.selected(), list.window(0)), (Some(0), Some(0..5)));
    // Tab never scrolls: it is the way past a long frame.
    list.handle(Key::Tab);
    assert_eq!((list.selected(), list.window(0)), (Some(1), Some(0..5)));
}

// GUARD: the_thumb_touches_an_end_only_when_the_content_does — tests/mutations.rs must show it red.
#[test]
fn the_thumb_touches_an_end_only_when_the_content_does() {
    assert_eq!(thumb(5, 5, 0), None, "content that fits has no scrollbar");
    assert_eq!(thumb(0, 5, 0), None);
    assert_eq!(thumb(9, 0, 0), None, "no track, no thumb");
    assert_eq!(thumb(40, 5, 0), Some(0..1));
    assert_eq!(thumb(40, 5, 35), Some(4..5));
    assert_eq!(thumb(40, 5, usize::MAX), Some(4..5), "offsets saturate");
    assert_eq!(thumb(10, 5, 1), Some(1..3), "one row down leaves the top");
    for total in 1..=64usize {
        for window in 1..=total {
            let max_offset = total - window;
            for offset in 0..=max_offset {
                let Some(range) = thumb(total, window, offset) else {
                    assert_eq!(total, window);
                    continue;
                };
                let track = window - range.len();
                assert!(!range.is_empty() && range.end <= window);
                if track >= 2 {
                    assert_eq!(range.start == 0, offset == 0, "{total}/{window}/{offset}");
                    assert_eq!(
                        range.end == window,
                        offset == max_offset,
                        "{total}/{window}/{offset}"
                    );
                }
                if offset > 0 {
                    let before = thumb(total, window, offset - 1).unwrap();
                    assert!(before.start <= range.start, "the thumb never moves back");
                }
            }
        }
    }
    assert_eq!(
        thumb(usize::MAX, usize::MAX - 1, 1),
        Some(1..usize::MAX - 1),
        "the widest domain neither overflows nor loses its last row"
    );
}

fn assert_bounds(list: &FoldList) {
    let limits = list.limits();
    let capacity = limits.height.max(1);
    let Some(selected) = list.selected() else {
        assert!(list.is_empty());
        assert_eq!((list.top(), list.total_rows()), (0, 0));
        assert_eq!(list.view().selection_count(), 0);
        return;
    };
    assert!(selected < list.len());
    assert_eq!(list.view().selection_count(), 1);
    assert!(list.top() <= list.total_rows().saturating_sub(capacity));
    for item in 0..list.len() {
        let rows = list.rows(item).unwrap();
        let window = list.window(item).unwrap();
        assert!(window.start <= window.end && window.end <= rows);
        assert!(
            window.len() <= limits.window.max(1),
            "a frame showed more than its window"
        );
        match list.state(item).unwrap() {
            FoldState::Plain => assert_eq!(window, 0..rows),
            FoldState::Collapsed => assert!(window.len() < rows),
            FoldState::Expanded => assert!(!window.is_empty()),
        }
    }
    if limits.height == 0 || limits.height > 4096 {
        return;
    }
    let layout = list.layout();
    assert!(layout.len() <= limits.height, "the list left its viewport");
    assert_eq!(
        layout.len(),
        list.total_rows().min(limits.height),
        "the viewport is filled whenever enough rows exist"
    );
    let header = layout.iter().position(
        |row| matches!(row, FoldRow::Header { item, selected: true, .. } if *item == selected),
    );
    let header = header.expect("the selected header left the viewport");
    if limits.height >= 2 {
        let frame = layout[header + 1..]
            .iter()
            .take_while(|row| !matches!(row, FoldRow::Header { .. }))
            .count();
        let expected = match list.state(selected).unwrap() {
            FoldState::Collapsed => list.window(selected).unwrap().len() + 1,
            _ => list.window(selected).unwrap().len(),
        };
        assert_eq!(frame, expected, "the selected frame is cut by the viewport");
    }
}

/// Every key leaves the numeric state inside its bounds, or panics the walk.
#[derive(Clone)]
struct Checked(FoldList);

impl Component for Checked {
    fn handle(&mut self, key: Key) -> Flow {
        let flow = self.0.handle(key);
        assert_bounds(&self.0);
        flow
    }

    fn view(&self) -> View {
        self.0.view()
    }

    fn fingerprint(&self) -> Fingerprint {
        self.0.fingerprint()
    }
}

// GUARD: the_selected_frame_stays_inside_the_viewport — tests/mutations.rs must show it red.
#[test]
fn the_selected_frame_stays_inside_the_viewport() {
    let mut list = FoldList::new([9, 9, 9, 9], limits(6, 4, 1));
    assert_bounds(&list);
    for key in [Key::Tab, Key::Tab, Key::Tab] {
        list.handle(key);
        assert_bounds(&list);
    }
    assert_eq!(list.selected(), Some(3));
    assert_eq!(list.top(), 6, "four three-row frames inside six rows");
    list.handle(Key::Right);
    assert_bounds(&list);
    assert_eq!(list.top(), 8, "the taller frame is pulled back into view");
    assert_eq!(list.scrollbar(), Some(4..6));
    list.handle(Key::Home);
    list.handle(Key::Home);
    assert_bounds(&list);
    assert_eq!((list.selected(), list.top()), (Some(0), 0));
    assert_eq!(list.scrollbar(), Some(0..2));
}

#[test]
fn the_bounded_fold_keyboard_walk_is_exhaustive() {
    let report = Explorer::new(FoldList::alphabet())
        .max_depth(256)
        .max_states(50_000)
        .explore(
            || Checked(FoldList::new([1, 7, 12], limits(7, 4, 2))),
            &[
                &properties::selection_is_always_in_range(),
                &properties::escape_always_closes_without_applying(),
                &properties::only_adjustable_rows_move(),
            ],
        );
    assert!(report.is_clean(), "{report}");
}

#[test]
fn a_live_tail_and_a_tiny_viewport_walk_clean() {
    for height in [0, 1, 2, 3] {
        let report = Explorer::new(FoldList::alphabet())
            .max_depth(256)
            .max_states(50_000)
            .explore(
                || {
                    let mut list = FoldList::new([6, 0], limits(height, 3, 1));
                    list.push_live(5);
                    Checked(list)
                },
                &[
                    &properties::selection_is_always_in_range(),
                    &properties::escape_always_closes_without_applying(),
                    &properties::only_adjustable_rows_move(),
                ],
            );
        assert!(report.is_clean(), "height {height}: {report}");
    }
}

#[test]
fn empty_zero_and_maximum_domains_stay_bounded() {
    let keys = FoldList::alphabet();
    for rows in [
        vec![],
        vec![0],
        vec![1],
        vec![usize::MAX],
        vec![usize::MAX, 3, usize::MAX],
    ] {
        for bounds in [
            limits(0, 0, 0),
            limits(1, 1, 1),
            limits(2, usize::MAX, usize::MAX),
            limits(usize::MAX, 3, 0),
            limits(usize::MAX, usize::MAX, usize::MAX),
        ] {
            let mut list = FoldList::new(rows.clone(), bounds);
            assert_bounds(&list);
            for _ in 0..3 {
                for key in &keys {
                    let flow = list.handle(*key);
                    assert_eq!(flow == Flow::Close(false), *key == Key::Esc);
                    assert_bounds(&list);
                }
            }
            list.handle(Key::End);
            list.handle(Key::End);
            assert_bounds(&list);
        }
    }
    let empty = FoldList::new([], limits(5, 3, 1));
    assert!(empty.layout().is_empty());
    assert_eq!((empty.scrollbar(), empty.state(0)), (None, None));
    assert_eq!((empty.rows(0), empty.window(0)), (None, None));
    assert!(
        FoldList::new([9], limits(0, 3, 1)).layout().is_empty(),
        "a zero-height list claims no visible row"
    );
}

#[test]
fn the_layout_names_every_cell_a_host_must_draw() {
    let mut list = FoldList::new([2, 9], limits(12, 4, 2));
    let live = list.push_live(5);
    assert_eq!(
        list.layout(),
        [
            FoldRow::Header {
                item: 0,
                selected: true,
                state: FoldState::Plain
            },
            FoldRow::Body {
                item: 0,
                line: 0,
                bar: BarCell::None
            },
            FoldRow::Body {
                item: 0,
                line: 1,
                bar: BarCell::None
            },
            FoldRow::Header {
                item: 1,
                selected: false,
                state: FoldState::Collapsed
            },
            FoldRow::Body {
                item: 1,
                line: 0,
                bar: BarCell::None
            },
            FoldRow::Body {
                item: 1,
                line: 1,
                bar: BarCell::None
            },
            FoldRow::Hint { item: 1, hidden: 7 },
            FoldRow::Header {
                item: live,
                selected: false,
                state: FoldState::Collapsed
            },
            // Streaming output previews its newest rows, under the hint.
            FoldRow::Hint {
                item: live,
                hidden: 3
            },
            FoldRow::Body {
                item: live,
                line: 3,
                bar: BarCell::None
            },
            FoldRow::Body {
                item: live,
                line: 4,
                bar: BarCell::None
            },
        ]
    );
    list.toggle(1);
    list.scroll(1, 2);
    let bars: Vec<_> = list
        .layout()
        .into_iter()
        .filter_map(|row| match row {
            FoldRow::Body { item: 1, line, bar } => Some((line, bar)),
            _ => None,
        })
        .collect();
    assert_eq!(
        bars,
        [
            (2, BarCell::Track),
            (3, BarCell::Thumb),
            (4, BarCell::Track),
            (5, BarCell::Track),
        ]
    );
    assert_eq!(list.scrollbar(), None, "the whole list fits");
}

#[test]
fn live_output_follows_its_tail_until_the_reader_scrolls_away() {
    let mut list = FoldList::new([], limits(10, 3, 1));
    let item = list.push_live(2);
    assert_eq!(list.selected(), Some(0));
    list.set_expanded(item, true);
    assert_eq!(list.window(item), Some(0..2));
    list.set_rows(item, 9);
    assert_eq!(list.window(item), Some(6..9), "new rows stay in view");
    list.scroll(item, -2);
    list.set_rows(item, 20);
    assert_eq!(list.window(item), Some(4..7), "a reader's place is kept");
    list.scroll(item, isize::MAX);
    list.set_rows(item, 21);
    assert_eq!(list.window(item), Some(18..21));
    list.finish(item);
    list.set_rows(item, 99);
    assert_eq!(
        (list.rows(item), list.window(item)),
        (Some(99), Some(18..21)),
        "finished output can be re-counted, and no longer follows its tail"
    );
    // A collapsed live item expands at its newest rows; a finished one opens
    // wherever it was left.
    let second = list.push_live(30);
    list.toggle(second);
    assert_eq!(list.window(second), Some(27..30));
    let third = list.push(30);
    list.toggle(third);
    assert_eq!(list.window(third), Some(0..3));
    list.set_rows(second, 2);
    assert_eq!(list.window(second), Some(0..2), "a shrinking body rebounds");
}

#[test]
fn pointer_entry_points_share_the_keyboard_bounds() {
    let mut list = FoldList::new([9, 1, 9], limits(8, 3, 1));
    list.select(2);
    assert_eq!(list.selected(), Some(2));
    list.select(99);
    assert_eq!(list.selected(), Some(2), "an absent item is not selected");
    list.toggle(2);
    assert_eq!(list.state(2), Some(FoldState::Expanded));
    list.toggle(1);
    assert_eq!(list.state(1), Some(FoldState::Plain), "nothing to unfold");
    list.scroll(2, 4);
    list.scroll(2, isize::MAX);
    list.scroll(0, 3);
    list.scroll(7, 1);
    assert_eq!(list.window(2), Some(6..9));
    assert_eq!(list.window(0), Some(0..1), "a collapsed preview stays put");
    list.toggle(7);
    list.set_expanded(7, true);
    list.set_rows(7, 1);
    list.finish(7);
    assert_bounds(&list);
    // PageDown moves at least one frame, and a viewport at a time otherwise.
    let mut paged = FoldList::new([1; 12], limits(6, 3, 1));
    paged.handle(Key::PageDown);
    assert_eq!(paged.selected(), Some(3));
    paged.handle(Key::PageDown);
    paged.handle(Key::PageDown);
    paged.handle(Key::PageDown);
    assert_eq!(paged.selected(), Some(11));
    paged.handle(Key::PageUp);
    assert_eq!(paged.selected(), Some(8));
    let mut tall = FoldList::new([5, 5], limits(1, 3, 1));
    tall.handle(Key::PageDown);
    assert_eq!(tall.selected(), Some(1));
    tall.handle(Key::PageUp);
    assert_eq!(tall.selected(), Some(0));
}

// GUARD: fold_offsets_and_the_viewport_top_stay_in_the_fingerprint — tests/mutations.rs must show it red.
#[test]
fn fold_offsets_and_the_viewport_top_stay_in_the_fingerprint() {
    let base = FoldList::new([9, 9, 9, 9], limits(6, 4, 1));
    let mut scrolled = base.clone();
    scrolled.set_expanded(0, true);
    let expanded = scrolled.fingerprint();
    scrolled.scroll(0, 1);
    assert_ne!(scrolled.fingerprint(), expanded, "a window offset is state");
    assert_ne!(expanded, base.fingerprint());

    // The same selection reached two ways rests on two different viewports.
    let mut from_below = base.clone();
    from_below.select(3);
    from_below.select(1);
    let mut from_above = base.clone();
    from_above.select(1);
    assert_eq!(from_below.view(), from_above.view());
    assert_ne!((from_below.top(), from_above.top()), (0, 0));
    assert_ne!(from_below.fingerprint(), from_above.fingerprint());

    let mut live = FoldList::new([], limits(6, 4, 1));
    live.push_live(9);
    let mut finished = live.clone();
    finished.finish(0);
    assert_ne!(live.fingerprint(), finished.fingerprint());
}

// GUARD: fold_list_has_no_host_effect_entry_points — tests/mutations.rs must show it red.
#[test]
fn fold_list_has_no_host_effect_entry_points() {
    let source = include_str!("../src/components/fold_list.rs");
    for effect in [
        "std::fs",
        "std::io",
        "std::net",
        "std::process",
        "std::env",
        "std::thread",
        "std::time",
        "include!",
        "include_str!",
        "extern crate",
        "unsafe {",
    ] {
        assert!(
            !source.contains(effect),
            "component introduced a host effect path: {effect}"
        );
    }
    let imports: Vec<_> = source
        .lines()
        .filter(|line| line.starts_with("use "))
        .collect();
    assert_eq!(
        imports,
        [
            "use core::ops::Range;",
            "use crate::{Component, Fingerprint, Flow, Key, Row, View};"
        ]
    );
    // Alongside the compiled leaf dependency gate, this pins the audited
    // standard-library boundary. It is not an effect system for arbitrary Rust.
}
