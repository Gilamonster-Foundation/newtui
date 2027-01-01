#![no_main]
//! No op sequence panics, and reported offsets are always usable on `text()`.
use libfuzzer_sys::{arbitrary, arbitrary::Arbitrary, fuzz_target};
use newtui::editor::{Edit, Editor, Input, Key};

#[derive(Arbitrary, Debug)]
enum Op {
    Insert(String),
    Set(String),
    Cursor(u16),
    Select(u16, u16),
    Press {
        key: u8,
        ch: char,
        ctrl: bool,
        alt: bool,
        shift: bool,
    },
}

fn key(n: u8, ch: char) -> Key {
    use Key::*;
    let named = [
        Backspace, Enter, Left, Right, Up, Down, Tab, Delete, Home, End, PageUp, PageDown, Esc,
    ];
    // Half of all presses are characters: that is where the Vi grammar lives.
    named.get(usize::from(n)).copied().unwrap_or(Char(ch))
}

fuzz_target!(|case: (u8, bool, Vec<Op>)| {
    let (preset, single, ops) = case;
    let edit = [Edit::Emacs, Edit::Nano, Edit::Vi][usize::from(preset % 3)];
    let mut editor = if single {
        Editor::single_line(edit)
    } else {
        Editor::new(edit)
    };
    for op in ops {
        match op {
            Op::Insert(text) => editor.insert(&text),
            Op::Set(text) => editor.set_text(&text),
            Op::Cursor(at) => {
                let _ = editor.set_cursor_byte(at.into());
            }
            Op::Select(a, b) => {
                let _ = editor.select_bytes(a.into(), b.into());
            }
            Op::Press {
                key: n,
                ch,
                ctrl,
                alt,
                shift,
            } => {
                let _ = editor.handle(Input {
                    key: key(n % 26, ch),
                    ctrl,
                    alt,
                    shift,
                });
            }
        }
        let text = editor.text();
        assert!(text.is_char_boundary(editor.cursor_byte()));
        if let Some(range) = editor.selection_bytes() {
            assert!(text.get(range).is_some());
        }
        assert!(
            !single || !text.contains('\n'),
            "single-line field grew a row"
        );
    }
});
