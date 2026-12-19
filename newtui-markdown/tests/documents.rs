use newtui::components::doc_tabs::{ExternalChange, Mode};
use newtui::{Flow, Key};
use newtui_markdown::{MarkdownEditor, MarkdownTabs, Save};
use ratatui::{backend::TestBackend, Terminal};

fn opened(text: &str) -> MarkdownTabs {
    let mut t = MarkdownTabs::default();
    t.open("a", "Runbook", text);
    t
}

#[test]
fn two_modes_share_one_source_and_cursor() {
    let mut t = opened("# test\r\n界e\u{301}");
    let original = t.document("a").unwrap().source().to_owned();
    let first = t.rendered().unwrap().clone();
    assert_eq!(t.rendered(), Some(&first));
    t.handle(Key::Ctrl('e'));
    t.handle(Key::Right);
    let pos = t.document("a").unwrap().cursor();
    for key in [Key::Ctrl('e'), Key::Ctrl('e')] {
        t.handle(key);
    }
    assert_eq!(t.document("a").unwrap().cursor(), pos);
    assert_eq!(t.document("a").unwrap().source(), original);
    t.handle(Key::Char('#'));
    assert_ne!(t.rendered(), Some(&first));
    assert!(t.tabs().active().unwrap().dirty);
    t.handle(Key::Backspace);
    assert!(!t.tabs().active().unwrap().dirty);
    assert_eq!(t.rendered(), Some(&first));
    t.open("b", "Runbook", "untouched");
    t.handle(Key::BackTab);
    assert_eq!(t.tabs().active().unwrap().mode, Mode::Edit);
    t.open("a", "Ignored", "different");
    assert_eq!(t.document("a").unwrap().cursor(), pos);
    assert_eq!(t.document("a").unwrap().source(), original);
}

// GUARD: external_writes_cannot_replace_a_dirty_buffer
#[test]
fn external_writes_cannot_replace_a_dirty_buffer() {
    let mut t = opened("local");
    t.handle(Key::Ctrl('e'));
    t.handle(Key::Char('x'));
    assert_eq!(
        t.external_change("a", "remote"),
        Some(ExternalChange::Conflict)
    );
    assert_eq!(t.document("a").unwrap().source(), "xlocal");
    assert_eq!(
        t.save(|_, _| -> Result<(), ()> { panic!() }),
        Ok(Save::Stale)
    );
    assert_eq!(t.overwrite(|_, _| Err("full")), Err("full"));
    assert!(t.tabs().active().unwrap().dirty && t.tabs().active().unwrap().stale);
    t.handle(Key::Ctrl('w'));
    assert_eq!(
        t.save(|_, _| -> Result<(), ()> { panic!() }),
        Ok(Save::PendingClose)
    );
    assert_eq!(t.handle(Key::Char('y')), Flow::Stay);
    assert_eq!(
        t.overwrite(|id, text| {
            assert_eq!((id, text), ("a", "xlocal"));
            Ok::<_, ()>(())
        }),
        Ok(Save::Saved)
    );
    assert!(!t.tabs().active().unwrap().dirty && !t.tabs().active().unwrap().stale);
    t.handle(Key::Char('z'));
    assert_eq!(t.save(|_, _| Err("full")), Err("full"));
    assert!(t.tabs().active().unwrap().dirty);
    t.handle(Key::Ctrl('w'));
    t.handle(Key::Enter);
    assert!(t.document("a").is_none());
    assert!(t.rendered().is_none());
    assert_eq!(t.save(|_, _| Ok::<_, ()>(())), Ok(Save::Empty));
    assert_eq!(t.external_change("a", "late"), None);
}

#[test]
fn scroll_is_preserved_and_clamped_on_reload() {
    let mut t = opened(&"abc def ".repeat(60));
    let mut term = Terminal::new(TestBackend::new(8, 4)).unwrap();
    term.draw(|f| t.draw_body(f, f.area())).unwrap();
    t.handle(Key::End);
    let end = t.document("a").unwrap().scroll();
    assert!(end > 5);
    assert_eq!(
        t.external_change("a", &"abc def ".repeat(100)),
        Some(ExternalChange::Reload)
    );
    assert_eq!(t.document("a").unwrap().scroll(), end);
    t.external_change("a", "new");
    assert_eq!(t.document("a").unwrap().scroll(), 0);
    assert_eq!(t.document("a").unwrap().source(), "new");
    t.handle(Key::Ctrl('w'));
    term.draw(|f| t.draw_body(f, f.area())).unwrap();
    assert_eq!(t.handle(Key::Esc), Flow::Close(false));
}

#[test]
fn graphemes_and_existing_line_endings_are_atomic() {
    let mut e = MarkdownEditor::new("界e\u{301}\r\n🧑‍🔧!");
    e.handle(Key::Right);
    e.handle(Key::Ctrl('d'));
    assert_eq!(e.source(), "界\r\n🧑‍🔧!");
    e.handle(Key::Down);
    assert_eq!(&e.source()[e.cursor()..], "!");
    e.handle(Key::Backspace);
    e.handle(Key::Backspace);
    assert_eq!(e.source(), "界!");
    e.handle(Key::Enter);
    assert_eq!(e.source(), "界\r\n!");
    e.handle(Key::Home);
    e.handle(Key::Up);
    assert_eq!(e.cursor(), 0);
}

#[test]
fn generated_unicode_edits_and_draws_include_empty_and_very_long_lines() {
    let mut sources = vec![String::new(), "A".repeat(70000)];
    let chars = [
        "界",
        "\u{301}",
        "\n",
        "\r",
        "x",
        "🧑‍🔧",
        "🇦🇺",
        "\t",
        "\u{200d}",
    ];
    for a in chars {
        for b in chars {
            sources.push(format!("{a}{b}{a}"));
        }
    }
    for source in sources {
        let mut t = opened(&source);
        for width in [1, 9, 55] {
            let mut term = Terminal::new(TestBackend::new(width, 3)).unwrap();
            term.draw(|f| t.draw_body(f, f.area())).unwrap();
            t.handle(Key::Ctrl('e'));
            for key in [
                Key::End,
                Key::Right,
                Key::Left,
                Key::Char('é'),
                Key::Char('\u{301}'),
                Key::Backspace,
                Key::Down,
                Key::Enter,
                Key::Up,
                Key::Ctrl('d'),
            ] {
                t.handle(key);
                let d = t.document("a").unwrap();
                assert!(d.source().is_char_boundary(d.cursor()));
            }
            term.draw(|f| t.draw_body(f, f.area())).unwrap();
            t.handle(Key::Ctrl('e'));
        }
    }
}
