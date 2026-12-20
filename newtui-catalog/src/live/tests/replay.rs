//! The same action sequence under different document policies.
use super::*;

/// #69. Document changes must reach the live editor as well as the guide.
/// Renaming an instance does not change the service that feeds it.
#[test]
fn a_renamed_single_line_footer_drives_the_real_scene() {
    let doc = include_str!("../../../../demos/layouts/session.yaml")
        .replace("id: prompt", "id: compose")
        .replace("max_rows: 3", "max_rows: 1");
    let mut d = Demo::new(Definition::parse(&doc, true).unwrap(), Theme::Light);
    d.advance(story::READY);
    d.current.editor.insert("first\nsecond\nlast line");
    let out = screen(&mut d, 60, 19);
    let frame = d.current.frame();
    assert_eq!((frame.editor, frame.editor_top), (1, 2), "{out}");
    assert!(out.contains("last line"));
    assert!(!out.contains("second"));
}

/// #69. A short terminal can start the tour with plain ASCII handles.
#[test]
fn short_recording_starts_in_ascii_with_a_scroll_away_banner() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../demos/layouts/session-scroll.yaml"
    );
    let opts = crate::options::Options::parse(
        ["--layout", path, "--ascii", "--theme", "light"]
            .into_iter()
            .map(str::to_owned),
    )
    .unwrap();
    let mut catalog = crate::Catalog::new(opts);
    let demo = catalog.live.as_mut().unwrap();
    demo.advance(story::READY - 1);
    let frame = screen(demo, 61, 16);
    assert!(
        frame.is_ascii() && frame.contains("Starting session"),
        "{frame}"
    );
    assert_eq!(demo.current.frame().banner, 0);
}

/// #69. The handle can hide the tail of the last preview row.
#[test]
fn preview_counts_every_unread_row_and_expansion_reveals_the_rest() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(story::READY);
    let long = "01234567890123456789012345678901234";
    d.current
        .editor
        .insert(&format!("top\nmiddle\n{long}\nlast"));
    press(&mut d, KeyCode::Enter);
    let first = screen(&mut d, 42, 24);
    assert!(first.contains("2 more") && !first.contains(long), "{first}");
    for key in [KeyCode::Tab, KeyCode::BackTab, KeyCode::Right] {
        press(&mut d, key);
    }
    let open = screen(&mut d, 42, 24);
    assert!(open.contains(long) && open.contains("last"), "{open}");
}

/// #69. Verify the source line and caret separately from their placement.
/// Timing and input are identical in both banner modes and at all caps.
#[test]
fn both_banner_policies_hold_the_same_line_at_all_three_limits() {
    for cap in [25, 40, 60] {
        let mut heights = Vec::new();
        for scroll in [false, true] {
            let mut def = Definition::session();
            def.tune(Slot::Header, |c| {
                if let Control::Status { pin, .. } = c {
                    *pin = if scroll { Pin::Scroll } else { Pin::OnReach };
                }
            });
            def.tune(Slot::Body, |c| {
                if let Control::Accordion { policy, .. } = c {
                    policy.window_percent = cap;
                }
            });
            let mut d = Demo::new(def, Theme::Light);
            screen(&mut d, 80, 24);
            d.advance(story::READY - 1);
            let before = screen(&mut d, 80, 24);
            assert!(before.contains("Opening session") && before.contains("disabled"));
            d.advance(1);
            let after = screen(&mut d, 80, 24);
            assert!(
                !after.contains("Opening session") && after.matches("Session ready").count() == 1
            );
            d.advance(39);
            let draft = snapshot(&d.current.editor);
            assert_eq!(draft.1, "Also check the ".len());
            d.advance(TOUR_SUBMIT + story::CHECKED - 64);
            for (width, height) in [(44, 16), (80, 24)] {
                let out = screen(&mut d, width, height);
                let s = &d.current;
                assert_eq!(s.history().selected_id(), Some("startup"));
                let start = s.history().window("startup").unwrap().start;
                assert_eq!(s.part(&s.entries[0], &s.frame()).rows[start].line, 5);
                assert!(out.contains(story::STARTUP[5]), "{out}");
                assert_eq!(draft, snapshot(&s.editor));
                assert_eq!(s.progress(), 1);
                assert_eq!(
                    s.ui.region("prompt").unwrap().region.area.y + s.frame().help as u16,
                    height - 1
                );
            }
            heights.push(d.current.frame().body);
            for key in [KeyCode::End, KeyCode::Esc] {
                press(&mut d, key);
            }
            assert_eq!(d.current.focus(), Focus::Input);
            assert!(d.current.history().following());
            assert_eq!(draft, snapshot(&d.current.editor));
        }
        assert_eq!(heights[1], heights[0] + 1);
    }
}
