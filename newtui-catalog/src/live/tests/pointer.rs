//! A real frame determines every pointer target.
use super::*;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

fn at(d: &mut Demo, w: u16, h: u16, needle: &str, offset: u16, kind: MouseEventKind) {
    use unicode_width::UnicodeWidthStr;
    let image = screen(d, w, h);
    let (row, column) = image
        .lines()
        .enumerate()
        .find_map(|(i, line)| line.find(needle).map(|j| (i, line[..j].width())))
        .unwrap_or_else(|| panic!("missing {needle} on {w}x{h}\n{image}"));
    d.mouse(MouseEvent {
        kind,
        row: row as u16,
        column: column as u16 + offset,
        modifiers: KeyModifiers::NONE,
    });
}

const LEFT: MouseEventKind = MouseEventKind::Down(MouseButton::Left);

#[test]
fn pointer_selects_and_edits_the_clicked_cell_in_either_container() {
    let mut d = Demo::new(Definition::session(), Theme::Dark).with_fields(true);
    d.advance(story::READY + 2);
    at(&mut d, 150, 42, "canary", 3, LEFT);
    press(&mut d, KeyCode::Char('!'));
    assert_eq!(d.fields.inputs[1].text(), "can!ary");
    assert_eq!(d.fields.inputs[0].text(), "eu-west");
    at(&mut d, 150, 42, "Write a prompt", 0, LEFT);
    assert!(d.paste("abc"));
    at(&mut d, 150, 42, "abc", 1, LEFT);
    press(&mut d, KeyCode::Char('!'));
    assert_eq!(d.current.editor.text(), "a!bc");
    at(&mut d, 77, 16, "Keep Virginia", 5, LEFT);
    press(&mut d, KeyCode::Char('!'));
    assert!(d.fields.inputs[2]
        .text()
        .ends_with("Keep !Virginia online."));
    at(&mut d, 77, 16, "Alt+m mode", 7, LEFT);
    assert_eq!(d.fields.inputs[2].edit(), Edit::Emacs);
    at(&mut d, 77, 16, "back", 1, LEFT);
    assert!(!d.fields.open);
    assert_eq!(d.current.editor.text(), "a!bc");
}

#[test]
fn pointer_hits_once_only_and_preserves_the_draft_through_reflow() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(story::READY + 1);
    d.current.editor.set_text("abc");
    at(
        &mut d,
        113,
        55,
        "Session ready",
        1,
        MouseEventKind::Up(MouseButton::Left),
    );
    assert!(d.tour);
    at(&mut d, 113, 55, "Session ready", 1, LEFT);
    assert_eq!(d.current.focus(), Focus::History);
    assert!(!d.tour);
    let id = d.current.history().selected_id().unwrap().to_owned();
    assert!(d.current.history().reading(&id).unwrap().expanded);
    at(
        &mut d,
        67,
        22,
        "Session ready",
        0,
        MouseEventKind::ScrollDown,
    );
    assert!(d.current.history().window(&id).unwrap().start > 0);
    at(&mut d, 67, 22, "Session ready", 2, LEFT);
    assert!(!d.current.history().reading(&id).unwrap().expanded);
    at(&mut d, 113, 55, "abc", 1, LEFT);
    press(&mut d, KeyCode::Char('z'));
    assert_eq!(d.current.editor.text(), "azbc");
    at(&mut d, 113, 55, "pause", 0, LEFT);
    assert!(d.paused);
    at(&mut d, 113, 55, "fields", 2, LEFT);
    assert!(d.fields.open);
}

#[test]
fn pointer_does_not_enable_early_submission_or_replay_mouse_motion_as_a_key() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    at(&mut d, 80, 24, "Starting...", 0, LEFT);
    assert!(d.tour);
    assert!(!d.paste("unready"));
    at(&mut d, 80, 24, "Starting...", 2, MouseEventKind::Moved);
    assert!(d.tour);
}

#[test]
fn pointer_chooses_a_table_row_then_returns_to_the_filter() {
    let mut d = Demo::new(Definition::deployment(), Theme::Light);
    at(&mut d, 109, 43, "Amsterdam", 0, LEFT);
    at(&mut d, 109, 43, "GET /checkout", 2, LEFT);
    assert_eq!(d.current.history().focused_child(), Some("ams"));
    assert_eq!(d.current.result(), 3);
    at(&mut d, 109, 43, "Filter hosts", 1, LEFT);
    assert!(d.current.accepts_input());
    assert_eq!(d.current.history().focused_child(), None);
    press(&mut d, KeyCode::Tab);
    assert_eq!(d.current.focus(), Focus::History);
}

#[test]
fn pointer_distinguishes_plan_history_and_wrapped_input_at_a_nonzero_origin() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(TOUR_SUBMIT + 2);
    let was_open = d.current.plan_open();
    at(&mut d, 89, 32, "  Plan    ", 2, LEFT);
    assert_eq!(d.current.focus(), Focus::Plan);
    assert_ne!(d.current.plan_open(), was_open);
    d.current.editor.set_text("zero\none\ntwo\n界e\u{301}ular");
    d.narrow = true;
    at(&mut d, 59, 19, "界", 3, LEFT);
    assert!(d.paste("!"));
    assert!(d.current.editor.text().ends_with("界e\u{301}!ular"));
}

#[test]
fn pointer_cancels_an_unfinished_operator_when_repositioning_in_the_same_prompt() {
    let mut d = Demo::new(Definition::session(), Theme::Dark).with_editor(Edit::Vi);
    d.advance(story::READY + 1);
    assert!(d.paste("red blue"));
    press(&mut d, KeyCode::Esc);
    press(&mut d, KeyCode::Char('d'));
    assert!(d.current.editor.pending());
    at(&mut d, 79, 19, "red blue", 1, LEFT);
    assert!(!d.current.editor.pending());
    press(&mut d, KeyCode::Char('w'));
    assert_eq!(d.current.editor.text(), "red blue");
}
