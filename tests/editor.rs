//! Editor contracts are exercised with plain inputs and an in-memory child rectangle.
#![cfg(feature = "editor")]
use newtui::editor::{ctrl, press, Bindings, Command, Edit, Editor, Input, Key, Mode, Step, Tab};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};

fn send(e: &mut Editor, key: Key) -> Step {
    e.handle(press(key))
}

fn type_keys(e: &mut Editor, text: &str) -> Step {
    text.chars()
        .fold(Step::Continue, |_, c| send(e, Key::Char(c)))
}

#[test]
fn submit_and_exit_are_requests_and_preserve_text_even_when_the_host_declines() {
    for mode in [Edit::Emacs, Edit::Nano, Edit::Vi] {
        let mut e = Editor::new(mode);
        type_keys(&mut e, "edit");
        assert_eq!(send(&mut e, Key::Enter), Step::Submit);
        assert_eq!(e.text(), "edit");
        assert_eq!(e.handle(ctrl('d')), Step::Submit);
        let result = match mode {
            Edit::Emacs => {
                assert_eq!(e.handle(ctrl('x')), Step::Continue);
                e.handle(ctrl('c'))
            }
            Edit::Nano => e.handle(ctrl('x')),
            Edit::Vi => {
                send(&mut e, Key::Esc);
                type_keys(&mut e, ":q");
                send(&mut e, Key::Enter)
            }
        };
        assert_eq!(result, Step::Eof);
        assert_eq!(e.text(), "edit");
        e.set_text("");
        assert_eq!(e.handle(ctrl('d')), Step::Eof);
    }
}

#[test]
fn emacs_and_nano_have_independent_buffers_commands_and_prefixes() {
    let mut emacs = Editor::new(Edit::Emacs);
    let mut nano = Editor::new(Edit::Nano);
    type_keys(&mut emacs, "abc");
    emacs.handle(ctrl('a'));
    type_keys(&mut emacs, "1");
    emacs.handle(ctrl('e'));
    emacs.handle(ctrl('o'));
    type_keys(&mut emacs, "two");
    emacs.handle(ctrl('x'));
    nano.insert("one\r\ntwo\rthree");
    nano.handle(ctrl('g'));
    assert!(nano.take_message().unwrap().contains("nano"));
    assert_eq!(nano.text(), "one\ntwo\nthree");
    assert_eq!(emacs.handle(ctrl('c')), Step::Eof);
    assert_eq!(emacs.text(), "1abc\ntwo");
    emacs.handle(ctrl('h'));
    assert!(emacs.take_message().unwrap().contains("emacs"));
    emacs.set_mode(Edit::Vi);
    assert_eq!(emacs.mode(), Some(Mode::Insert));
    assert_eq!(emacs.text(), "1abc\ntwo");
    assert_eq!(emacs.cursor(), (1, 3));
}

#[test]
fn vi_operators_find_repeat_undo_jumps_tabs_and_ex_confirmation_survive_extraction() {
    let mut e = Editor::new(Edit::Vi);
    e.insert("one two three\nalpha beta gamma");
    send(&mut e, Key::Esc);
    assert_eq!(e.mode(), Some(Mode::Normal));
    type_keys(&mut e, "gg0dw");
    assert_eq!(e.text(), "two three\nalpha beta gamma");
    type_keys(&mut e, "u");
    assert_eq!(e.text(), "one two three\nalpha beta gamma");
    e.handle(ctrl('r'));
    assert_eq!(e.text(), "two three\nalpha beta gamma");
    type_keys(&mut e, "0ft");
    assert_eq!(e.cursor(), (0, 4));
    type_keys(&mut e, ",");
    assert_eq!(e.cursor(), (0, 0));
    type_keys(&mut e, ";");
    assert_eq!(e.cursor(), (0, 4));
    type_keys(&mut e, "G");
    assert_eq!(e.cursor().0, 1);
    e.handle(ctrl('o'));
    assert_eq!(e.cursor(), (0, 4));
    send(&mut e, Key::Tab);
    assert_eq!(e.cursor().0, 1);
    assert_eq!(type_keys(&mut e, "gt"), Step::Tab(Tab::Next));
    assert_eq!(type_keys(&mut e, "4gt"), Step::Tab(Tab::Goto(4)));
    assert_eq!(type_keys(&mut e, "2gT"), Step::Tab(Tab::Prev(2)));
    type_keys(&mut e, ":wq");
    assert_eq!(e.ex(), Some("wq"));
    assert_eq!(send(&mut e, Key::Enter), Step::Continue);
    assert!(e.confirming());
    assert_eq!(type_keys(&mut e, "n"), Step::Continue);
    assert!(!e.confirming());
    type_keys(&mut e, ":x");
    send(&mut e, Key::Enter);
    assert_eq!(type_keys(&mut e, "y"), Step::SubmitQuit);
    type_keys(&mut e, ":w");
    assert_eq!(send(&mut e, Key::Enter), Step::Submit);
    assert_eq!(e.text(), "two three\nalpha beta gamma");
}

#[test]
fn a_single_line_field_cannot_gain_a_hidden_row_by_paste_shortcut_or_vi_open() {
    for edit in [Edit::Vi, Edit::Nano, Edit::Emacs] {
        let mut field = Editor::single_line(edit);
        field.insert("a\r\nb\rc\nd");
        assert_eq!(field.text(), "a b c d");
        field.handle(Input {
            shift: true,
            ..press(Key::Enter)
        });
        field.handle(ctrl('m'));
        field.handle(ctrl('o'));
        if edit == Edit::Vi {
            send(&mut field, Key::Esc);
            type_keys(&mut field, "oO");
        }
        field.command(Command::Newline);
        assert_eq!(field.lines().len(), 1);
        field.set_text("New\nYork");
        assert_eq!(field.text(), "New York");
        assert_eq!(send(&mut field, Key::Enter), Step::Submit);
    }
}

#[test]
fn the_host_can_replace_submit_and_normal_motion_without_taking_the_letters_from_insert() {
    let mut keys = Bindings::default();
    keys.replace(Command::Submit, [ctrl('s')]);
    keys.normal
        .replace(Command::Key(press(Key::Char('h'))), [press(Key::Char('z'))]);
    let mut e = Editor::new(Edit::Vi);
    for c in "zzhh".chars() {
        e.handle_with(press(Key::Char(c)), &keys);
    }
    assert_eq!(e.text(), "zzhh");
    assert_eq!(e.handle_with(press(Key::Enter), &keys), Step::Ignored);
    assert_eq!(e.handle_with(ctrl('s'), &keys), Step::Submit);
    e.handle_with(press(Key::Esc), &keys);
    assert_eq!(e.cursor(), (0, 3));
    assert_eq!(e.handle_with(press(Key::Char('h')), &keys), Step::Ignored);
    e.handle_with(press(Key::Char('z')), &keys);
    assert_eq!(e.cursor(), (0, 2));
    e.handle_with(press(Key::Char('i')), &keys);
    e.handle_with(press(Key::Char('z')), &keys);
    assert_eq!(e.text(), "zzzhh");
    let empty = Bindings::new();
    for key in [
        press(Key::Esc),
        press(Key::Enter),
        ctrl('x'),
        ctrl('c'),
        ctrl('d'),
    ] {
        assert_eq!(e.handle_with(key, &empty), Step::Ignored);
    }
    assert_eq!(e.text(), "zzzhh");
}

#[test]
fn mounts_clip_to_their_container_and_survive_resizing_while_a_command_is_pending() {
    let mut e = Editor::new(Edit::Vi);
    e.insert("東京 café\ntext and more");
    assert!(e.set_cursor_byte("東京 ca".len()));
    assert!(!e.set_cursor_byte(1));
    assert_eq!(e.cursor_byte(), "東京 ca".len());
    send(&mut e, Key::Esc);
    type_keys(&mut e, ":help");
    let cursor = e.cursor();
    let parent = Rect::new(0, 0, 25, 8);
    for (w, h) in [(16, 4), (3, 1), (1, 1), (0, 0), (19, 5)] {
        let child = Rect::new(3, 2, w, h);
        let mut buf = Buffer::empty(parent);
        for cell in &mut buf.content {
            cell.set_symbol("~");
        }
        (&e).render(child, &mut buf);
        for y in 0..parent.height {
            for x in 0..parent.width {
                if !child.contains((x, y).into()) {
                    assert_eq!(buf[(x, y)].symbol(), "~");
                }
            }
        }
        if w > 8 {
            let row = (3..3 + w)
                .map(|x| buf[(x, 1 + h)].symbol())
                .collect::<String>();
            assert!(row.contains(":help"), "{row}");
        }
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.ex(), Some("help"));
        assert_eq!(e.text(), "東京 café\ntext and more");
    }
}

#[test]
fn editing_and_cursor_placement_keep_grapheme_clusters_intact() {
    let mut e = Editor::new(Edit::Emacs);
    let prefix = "東e\u{301}";
    e.insert(&format!("{prefix}👩‍🔬!"));
    send(&mut e, Key::Left);
    send(&mut e, Key::Backspace);
    assert_eq!(e.text(), format!("{prefix}!"));
    assert_eq!(e.cursor_byte(), prefix.len());
    assert!(!e.set_cursor_byte("東e".len()));
    send(&mut e, Key::Left);
    assert_eq!(e.cursor_byte(), "東".len());
    send(&mut e, Key::Delete);
    assert_eq!(e.text(), "東!");
}

#[test]
fn selection_and_mode_transfer_never_move_another_fields_draft_or_pending_answer() {
    let mut one = Editor::new(Edit::Vi);
    one.set_text(
        "abc
東京",
    );
    assert!(one.select_bytes(7, 1));
    assert_eq!(one.cursor(), (0, 1));
    assert_eq!(one.selection(), Some(((0, 1), (1, 1))));
    assert!(!one.select_bytes(2, 5));
    assert_eq!(one.selection(), Some(((0, 1), (1, 1))));
    one.cancel_selection();
    assert!(one.selection().is_none());
    send(&mut one, Key::Esc);
    type_keys(&mut one, "d");
    assert!(one.pending());
    one.set_text("");
    assert!(!one.pending());
    let mut other = Editor::new(Edit::Vi);
    other.set_text("other");
    other.restore_vi(one.take_vi());
    assert_eq!(one.mode(), Some(Mode::Insert));
    assert_eq!(other.mode(), Some(Mode::Normal));
    assert_eq!(other.text(), "other");
}

#[test]
fn shifted_normal_commands_still_work_through_a_custom_map() {
    let mut e = Editor::new(Edit::Vi);
    e.insert(
        "hello
there",
    );
    let mut keys = Bindings::default();
    keys.replace(Command::Submit, [ctrl('s')]);
    e.handle_with(press(Key::Esc), &keys);
    e.handle_with(press(Key::Char('g')), &keys);
    e.handle_with(press(Key::Char('g')), &keys);
    assert_eq!(e.cursor().0, 0);
    let upper = Input {
        shift: true,
        ..press(Key::Char('G'))
    };
    assert_eq!(e.handle_with(upper, &keys), Step::Continue);
    assert_eq!(e.cursor().0, 1);
    e.handle_with(press(Key::Char('i')), &keys);
    e.handle_with(
        Input {
            shift: true,
            ..press(Key::Char('A'))
        },
        &keys,
    );
    assert!(e.text().contains('A'));
}

#[test]
fn visual_character_selection_and_operator_counts_work_on_wide_text() {
    let mut e = Editor::new(Edit::Vi);
    e.insert("東京 now please");
    send(&mut e, Key::Esc);
    type_keys(&mut e, "0v");
    assert_eq!(e.mode(), Some(Mode::Visual));
    type_keys(&mut e, "ld");
    assert_eq!(e.text(), " now please");
    assert_eq!(e.mode(), Some(Mode::Normal));
    type_keys(&mut e, "u");
    assert_eq!(e.text(), "東京 now please");
    type_keys(&mut e, "0vll");
    send(&mut e, Key::Esc);
    assert!(e.selection().is_none());
    type_keys(&mut e, "0vly");
    assert_eq!(e.mode(), Some(Mode::Normal));
    type_keys(&mut e, "$p");
    assert!(e.text().ends_with("東京"));
    e.set_text("one two three");
    type_keys(&mut e, "02dw");
    assert_eq!(e.text(), "three");
    type_keys(&mut e, "09999999999999999999999999999999999999999999l");
    assert_eq!(e.cursor(), (0, 5));
}

#[test]
fn undo_redo_and_help_are_local_in_a_reusable_field() {
    let mut e = Editor::single_line(Edit::Nano);
    e.set_placeholder("type a label");
    e.insert("old");
    e.handle(ctrl('k'));
    e.command(Command::Clear);
    e.insert("new");
    e.command(Command::Undo);
    assert_eq!(e.text(), "");
    e.command(Command::Redo);
    assert_eq!(e.text(), "new");
    e.set_mode(Edit::Emacs);
    e.handle(ctrl('x'));
    type_keys(&mut e, "O");
    assert_eq!(e.text(), "newO");
    assert_eq!(e.command(Command::Exit), Step::Eof);
    assert_eq!(e.text(), "newO");
}

#[test]
fn byte_ranges_are_valid_for_backwards_selections_and_survive_rendering() {
    let mut e = Editor::new(Edit::Nano);
    e.insert(
        "First
東京 and cafe\u{301}",
    );
    assert!(e.select_bytes(
        "First
東京"
            .len(),
        2
    ));
    assert_eq!(e.selection_bytes(), Some(2..12));
    let mut buf = Buffer::empty(Rect::new(2, 2, 10, 3));
    (&e).render(Rect::new(1, 1, 30, 8), &mut buf);
    assert_eq!(
        &e.text()[e.selection_bytes().unwrap()],
        "rst
東京"
    );
    e.handle(ctrl('k'));
    assert_eq!(e.text(), "Fi and cafe\u{301}");
    e.handle(ctrl('u'));
    assert_eq!(
        e.text(),
        "First
東京 and cafe\u{301}"
    );
}

#[test]
fn nano_can_cut_and_uncut_a_whole_line_including_its_newline() {
    let mut e = Editor::new(Edit::Nano);
    e.set_text(
        "abc
second
third",
    );
    assert!(e.set_cursor_byte(7));
    e.handle(ctrl('k'));
    assert_eq!(
        e.text(),
        "abc
third"
    );
    e.handle(ctrl('u'));
    assert_eq!(
        e.text(),
        "abc
second
third"
    );
    e.handle(ctrl('x'));
    assert_eq!(
        e.text(),
        "abc
second
third"
    );
}

#[test]
fn command_line_and_confirmation_isolate_the_draft_from_an_unrelated_clear() {
    let mut e = Editor::new(Edit::Vi);
    e.set_text("keep");
    send(&mut e, Key::Esc);
    type_keys(&mut e, ":wq");
    assert_eq!(e.command(Command::Clear), Step::Ignored);
    send(&mut e, Key::Enter);
    assert!(e.confirming());
    assert_eq!(e.command(Command::Clear), Step::Ignored);
    assert_eq!(e.text(), "keep");
    send(&mut e, Key::Esc);
    assert!(!e.confirming());
}

#[test]
fn vi_find_replace_uppercase_open_and_join_work_without_a_terminal() {
    let mut e = Editor::new(Edit::Vi);
    e.set_text("one two");
    send(&mut e, Key::Esc);
    type_keys(&mut e, "0ftre");
    assert_eq!(e.text(), "one ewo");
    type_keys(&mut e, "Otop");
    assert_eq!(
        e.text(),
        "top
one ewo"
    );
    send(&mut e, Key::Esc);
    type_keys(&mut e, "J");
    assert_eq!(e.text(), "top one ewo");
    type_keys(&mut e, "oend");
    assert_eq!(
        e.text(),
        "top one ewo
end"
    );
    e.handle(ctrl('o'));
    type_keys(&mut e, "0");
    assert_eq!(e.mode(), Some(Mode::Insert));
    assert_eq!(e.cursor(), (1, 0));
    send(&mut e, Key::Esc);
    type_keys(&mut e, ":jumps");
    send(&mut e, Key::Enter);
    assert!(e.take_message().unwrap().contains("jumps"));
}

#[test]
fn pointer_uses_the_mounted_viewport_and_never_crosses_the_child_border() {
    let mut e = Editor::single_line(Edit::Vi);
    e.set_text("123456789");
    let area = Rect::new(7, 3, 5, 1);
    let mut buf = Buffer::empty(area);
    (&e).render(area, &mut buf);
    assert!(!e.click(area, 6, 3));
    assert!(!e.click(area, 12, 3));
    let digit = buf[(8, 3)].symbol().parse::<usize>().unwrap();
    assert!(e.click(area, 8, 3));
    assert_eq!(e.cursor_byte(), digit - 1);
    e.set_text("a界b");
    e.set_cursor_byte(0);
    (&e).render(area, &mut buf);
    assert!(e.click(area, 10, 3));
    assert_eq!(e.cursor_byte(), "a界".len());
    type_keys(&mut e, "!");
    assert_eq!(e.text(), "a界!b");
    send(&mut e, Key::Esc);
    type_keys(&mut e, ":w");
    assert!(!e.click(area, 8, 3));
    assert_eq!(e.ex(), Some("w"));
}
