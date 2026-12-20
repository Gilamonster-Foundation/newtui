//! Visible ranges for authored text and bounded live output use one list.
use newtui::{
    components::{
        accordion::{Accordion, AccordionSpec, Action, Item, Presentation},
        fold_list::FoldRow,
    },
    interface::Policy,
    Component, Key,
};

fn job(id: &str, rows: usize, live: bool) -> (Item, Presentation) {
    (
        Item::new(id, "Test", "").active(live).detail("log", rows),
        Presentation::Activity,
    )
}
fn prompt(rows: usize, preview_rows: u16) -> (Item, Presentation) {
    (
        Item::new("human", "User", "").detail("text", rows),
        Presentation::Authored { preview_rows },
    )
}
fn fixture(height: usize) -> Accordion {
    Accordion::new(
        AccordionSpec::new(height, Policy::default().detail_rows(height)),
        [],
    )
    .unwrap()
}

#[test]
fn budget_includes_the_live_handle_and_shows_the_latest_rows() {
    let p = Policy::default();
    assert_eq!(p.detail_rows(0), 0);
    assert_eq!(p.detail_rows(1), 0);
    assert_eq!(p.detail_rows(2), 1);
    assert_eq!(p.detail_rows(20), 7);
    assert_eq!(
        Policy {
            window_percent: 100,
            ..p
        }
        .detail_rows(usize::MAX),
        usize::MAX - 1
    );
    let mut a = fixture(20);
    for n in 1usize..=25 {
        a.refresh_entries([job("tests", n, true)]).unwrap();
        let w = a.entry_window("tests").unwrap();
        assert_eq!(w.rows, n.saturating_sub(7)..n);
        assert_eq!(w.hidden_before(), n.saturating_sub(7));
        assert_eq!(w.hidden_after(), 0);
        assert!(w.header);
        assert_eq!(a.layout().len(), n.min(7) + 1);
        assert!(matches!(a.layout().first(), Some(FoldRow::Header { .. })));
    }
    a.refresh_entries([job("tests", 25, false)]).unwrap();
    assert_eq!(a.layout().len(), 1);
    a.resize(1, 0);
    assert_eq!(a.layout().len(), 1);
    a.resize(0, 0);
    assert!(a.layout().is_empty());
    assert!(!a.entry_window("tests").unwrap().header);
}

#[test]
fn authored_rows_have_no_extra_header_and_only_overflow_gets_a_handle() {
    for total in [0, 1, 3, 4, 200] {
        let mut a = fixture(20);
        a.refresh_entries([prompt(total, 3)]).unwrap();
        let w = a.entry_window("human").unwrap();
        assert_eq!(a.layout().len(), total.min(3));
        assert_eq!(w.rows, 0..total.min(3));
        assert!(!w.header);
        assert_eq!(w.disclosure(12, 12, |_| 3).is_some(), total > 3);
        assert_eq!(w.hidden_after(), total.saturating_sub(3));
        if total <= 3 {
            assert_eq!(a.dispatch(Key::Enter), Action::Ignored);
            continue;
        }
        // A wide grapheme displaced by the handle is still unread.
        let hint = w.disclosure(12, 12, |_| 3).unwrap();
        assert_eq!(
            (hint.row, hint.text_cells, hint.unread_rows),
            (2, 9, total - 2)
        );
        assert_eq!(w.disclosure(12, 9, |_| 3).unwrap().unread_rows, total - 3);
        assert_eq!(w.disclosure(1, 12, |_| 4).unwrap().text_cells, 0);
        assert_eq!(a.click(1), Action::Ignored);
        assert!(matches!(a.click(2), Action::Expansion { open: true, .. }));
        assert!(a
            .entry_window("human")
            .unwrap()
            .disclosure(12, 12, |_| 3)
            .is_none());
        let mut seen = Vec::new();
        loop {
            let range = a.window("human").unwrap();
            for line in a.layout() {
                let FoldRow::Body { item: 0, line, .. } = line else {
                    panic!("{line:?}")
                };
                assert!(range.contains(&line));
                if line >= seen.len() {
                    seen.push(line);
                }
            }
            if range.end == total {
                break;
            }
            assert!(matches!(a.dispatch(Key::PageDown), Action::Scrolled(_)));
        }
        assert_eq!(seen, (0..total).collect::<Vec<_>>());
        a.dispatch(Key::Left);
        assert_eq!(a.window("human"), Some(0..3));
    }
}

#[test]
fn mixed_sources_rewrap_by_retained_position_and_keep_explicit_choices() {
    let mut a = fixture(20);
    a.refresh_entries([
        job("before", 60, true),
        prompt(40, 3),
        job("after", 80, true),
    ])
    .unwrap();
    a.dispatch(Key::Left);
    a.dispatch(Key::BackTab);
    a.dispatch(Key::Enter);
    a.dispatch(Key::PageDown);
    let source_offset = a.window("human").unwrap().start * 12;
    a.refresh_entries([
        job("before", 60, false),
        prompt(80, 3),
        job("after", 90, true),
    ])
    .unwrap();
    let before = a.fingerprint();
    assert!(!a.restore_row("human", "other", 13));
    assert_eq!(before, a.fingerprint());
    assert!(a.restore_row("human", "text", source_offset / 6));
    assert_eq!(a.window("human"), Some(40..60));
    assert_eq!(a.window("after"), Some(0..0));
    a.dispatch(Key::End);
    assert!(a.following());
    assert_eq!(a.window("human"), Some(40..60));
    a.refresh_entries([(
        Item::new("after", "Tests", "expired"),
        Presentation::Activity,
    )])
    .unwrap();
    assert!(a.entry_window("after").unwrap().unavailable());
    assert_eq!(a.layout().len(), 1);
}

#[test]
fn show_all_is_scrollable_even_in_one_row_and_presentation_is_observable() {
    let mut a = fixture(1);
    a.refresh_entries([prompt(100, 0)]).unwrap();
    assert_eq!(a.dispatch(Key::Down), Action::Scrolled(1));
    assert_eq!(a.window("human"), Some(1..2));
    assert!(a
        .entry_window("human")
        .unwrap()
        .disclosure(2, 2, |_| 1)
        .is_none());
    let before = a.fingerprint();
    a.refresh_entries([prompt(100, 3)]).unwrap();
    assert_ne!(before, a.fingerprint());
    a.resize(4, 1);
    assert_eq!(a.window("human"), Some(0..3));
    assert_eq!(
        a.dispatch(Key::Right),
        Action::Expansion {
            id: "human".into(),
            open: true
        }
    );
    a.dispatch(Key::End);
    assert_eq!(a.window("human"), Some(96..100));
}

#[test]
fn handle_reserves_space_without_overwriting_the_retained_source() {
    use newtui::{Tone, WidgetLine};
    let rows = ["first", "second", "abcdefghij", "last"];
    let mut a = fixture(5);
    a.refresh_entries([prompt(rows.len(), 3)]).unwrap();
    let draw = |a: &Accordion| {
        a.output(
            10,
            |_| Tone::Plain,
            |_, i, _| WidgetLine::new(vec![newtui::Run::new(rows[i], Tone::Plain)]),
        )
    };
    let collapsed = draw(&a);
    assert_eq!(collapsed.lines[0].text(), "first     ");
    assert_eq!(collapsed.lines[2].text(), "abcdef> +2");
    a.dispatch(Key::Right);
    let expanded = draw(&a);
    for (line, expected) in expanded.lines.iter().zip(rows) {
        assert_eq!(line.text().trim_end(), expected);
    }
    a.dispatch(Key::Left);
    assert_eq!(draw(&a), collapsed);
}

#[test]
fn unbroken_wide_paste_round_trips_through_host_measured_rows() {
    use unicode_width::UnicodeWidthStr;
    let text = "界".repeat(12_003);
    let rows: Vec<_> = text
        .as_bytes()
        .chunks(4 * "界".len())
        .map(|row| std::str::from_utf8(row).unwrap())
        .collect();
    let mut a = fixture(20);
    a.refresh_entries([prompt(rows.len(), 3)]).unwrap();
    let preview = a.entry_window("human").unwrap();
    let hint = preview
        .disclosure(8, rows[2].width(), |n| format!("+{n}").len())
        .unwrap();
    assert_eq!(
        (hint.row, hint.text_cells, hint.unread_rows),
        (2, 3, rows.len() - 2)
    );
    let prefix: String = rows[hint.row].chars().take(hint.text_cells / 2).collect();
    assert_eq!(prefix, "界");
    a.dispatch(Key::Right);
    let mut read = String::new();
    let mut through = 0;
    loop {
        let range = a.window("human").unwrap();
        assert!(range.contains(&through));
        read.push_str(&rows[through..range.end].concat());
        through = range.end;
        if through == rows.len() {
            break;
        }
        a.dispatch(Key::PageDown);
    }
    assert_eq!(read, text);
    a.dispatch(Key::Left);
    assert_eq!(a.entry_window("human"), Some(preview));
}
