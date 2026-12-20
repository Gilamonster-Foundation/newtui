mod pointer;
use super::*;
use content_addressable::ContentAddressable;
use ratatui::crossterm::event::KeyModifiers;
use ratatui::{backend::TestBackend, Terminal};

fn screen(demo: &mut Demo, w: u16, h: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| demo.draw(f)).unwrap();
    term.backend()
        .buffer()
        .content()
        .chunks(w as usize)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn press(d: &mut Demo, key: KeyCode) {
    d.handle(KeyEvent::new(key, KeyModifiers::NONE));
}

#[test]
fn documents_and_runbooks_replay_the_rust_definition() {
    for (def, json, yaml, block, sections, diagram) in [
        (
            Definition::session(),
            include_str!("../../../demos/layouts/session.json"),
            include_str!("../../../demos/layouts/session.yaml"),
            include_str!("../../../demos/runbooks/session.md"),
            include_str!("../../../demos/runbooks/session-sections.md"),
            include_str!("../../../demos/runbooks/session-diagram.md"),
        ),
        (
            Definition::deployment(),
            include_str!("../../../demos/layouts/deployment.json"),
            include_str!("../../../demos/layouts/deployment.yaml"),
            include_str!("../../../demos/runbooks/deployment.md"),
            include_str!("../../../demos/runbooks/deployment-sections.md"),
            include_str!("../../../demos/runbooks/deployment-diagram.md"),
        ),
    ] {
        let mut variants = [
            def.clone(),
            Definition::parse(json, false).unwrap(),
            Definition::parse(yaml, true).unwrap(),
            Definition::runbook(block).unwrap(),
            Definition::runbook(sections).unwrap(),
            Definition::runbook(diagram).unwrap(),
        ]
        .map(|layout| {
            assert_eq!(layout, def);
            layout
                .bound()
                .definition()
                .ensure_content_id(&def.bound().definition().content_id().unwrap())
                .unwrap();
            Demo::new(layout, Theme::Dark)
        });
        for (ticks, w, h) in [
            (0, 102, 57),
            (24, 80, 24),
            (7, 50, 19),
            (15, 94, 36),
            (13, 35, 11),
            (24, 102, 57),
        ] {
            let frames = variants.each_mut().map(|d| {
                d.advance(ticks);
                let frame = screen(d, w, h);
                (
                    frame,
                    d.current.ui.snapshot(),
                    std::mem::take(&mut d.current.trace),
                )
            });
            for frame in &frames[1..] {
                assert_eq!(frames[0], *frame);
            }
        }
    }
}

#[test]
fn launch_overflows_then_folds_once() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(story::READY - 1);
    let boot = screen(&mut d, 80, 24);
    assert!(
        boot.contains("Starting session") && boot.contains("Opening session"),
        "{boot}"
    );
    press(&mut d, KeyCode::Char('x'));
    d.advance(1);
    let ready = screen(&mut d, 80, 24);
    assert_eq!(ready.matches("Session ready").count(), 1);
    assert!(!ready.contains("Opening session"));
    assert!(d.current.editor.text().is_empty());
}

#[test]
fn actions_finish_in_reverse_and_keep_the_sixth_line_and_cursor() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    screen(&mut d, 102, 57);
    d.advance(TOUR_SUBMIT + 25);
    let first = screen(&mut d, 102, 57);
    assert!(first.contains(story::STARTUP[5]), "{first}");
    let draft = snapshot(&d.current.editor);
    assert!(draft.1 > 0 && draft.1 < draft.0.len());
    d.advance(12);
    let narrow = screen(&mut d, 44, 16);
    let large = screen(&mut d, 102, 57);
    assert!(narrow.contains(story::STARTUP[5]), "{narrow}");
    assert!(
        large.contains(story::STARTUP[5]) && large.contains("1 of 3"),
        "{large}"
    );
    assert_eq!(draft, snapshot(&d.current.editor));
    assert_eq!(d.current.history().selected_id(), Some("startup"));
    assert!(!d.current.history().reading("config").unwrap().expanded);
    assert!(d.current.history().reading("tests").unwrap().expanded);
    press(&mut d, KeyCode::End);
    press(&mut d, KeyCode::Esc);
    assert!(d.current.history().following());
    assert_eq!(d.current.focus(), Focus::Input);
    assert_eq!(draft, snapshot(&d.current.editor));
}

/// The 44-column inspector used to paint the latency over "503 timeout".
#[test]
fn compact_table_leaves_room_between_result_and_latency() {
    let mut d = Demo::new(Definition::deployment(), Theme::Light);
    d.advance(31);
    let frame = screen(&mut d, 100, 44);
    let row = frame
        .lines()
        .find(|line| line.contains("GET /checkout"))
        .unwrap();
    assert!(row.contains("503 timeout  2,420 ms"), "{row}");
    for line in frame
        .lines()
        .filter(|l| l.contains("GET /health") && l.contains("200"))
    {
        assert!(line.contains(" ms"), "{line}");
        if line.contains('%') {
            assert!(line.contains("% live"), "{line}");
        }
    }
}

#[test]
fn replay_reflows_beside_its_definition_and_restores_without_rewriting_input() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    screen(&mut d, 100, 57);
    d.advance(67);
    let draft = snapshot(&d.current.editor);
    d.advance(6);
    let inspector = screen(&mut d, 100, 57);
    assert!(inspector.contains("window_percent: 40"), "{inspector}");
    assert_eq!(d.current.size.0, 44);
    assert!(inspector.contains("Preserving two local edits"));
    assert!(inspector.contains("startup") && inspector.contains("Line 6"));
    d.advance(12);
    screen(&mut d, 100, 57);
    assert_eq!(d.current.size.0, 100);
    assert_eq!(snapshot(&d.current.editor), draft);
}

#[test]
fn banner_follows_overflow_and_home_can_restore_it() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(6);
    screen(&mut d, 100, 57);
    assert_eq!(d.current.frame().banner, 5);
    screen(&mut d, 100, 24);
    assert_eq!(d.current.frame().banner, 1);
    d.current.key(Key::Tab);
    d.current.key(Key::Home);
    assert_eq!(d.current.frame().banner, 5);
}

#[test]
fn narrow_session_preserves_words_and_shows_the_running_count() {
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(69);
    let short = screen(&mut d, 46, 16);
    assert!(short.contains(" 2 running"), "{short}");
    assert!(short.contains("macOS."), "{short}");
    assert!(
        short.contains("gateway") && !short.contains("gateway    m "),
        "{short}"
    );
    assert!(short
        .lines()
        .last()
        .unwrap()
        .contains(story::DRAFT.split_at(15).1));
}

#[test]
fn short_and_long_prompts_render_each_grapheme_once_when_opened() {
    for text in [
        "a",
        "a\nb\nc",
        "a\nb\nc\nd",
        "aaaa bbbbb ccccc ddddd",
        "🙂🙂🙂🙂🙂🙂🙂🙂",
        "",
    ] {
        let rows = text::wrap(text, 6);
        for (i, line) in text.split('\n').enumerate() {
            assert_eq!(
                rows.iter()
                    .filter(|r| r.line == i)
                    .map(|r| r.text)
                    .collect::<String>(),
                line
            );
        }
    }
    let mut d = Demo::new(Definition::session(), Theme::Light);
    d.advance(story::READY);
    let big = "界".repeat(1024);
    d.current.editor.insert(&big);
    press(&mut d, KeyCode::Enter);
    screen(&mut d, 70, 24);
    let s = &mut d.current;
    assert_eq!(s.entries[1].body, big);
    assert_eq!(s.part(&s.entries[1], &s.frame()).range, 0..3);
    s.key(Key::Tab);
    s.key(Key::BackTab);
    s.key(Key::Right);
    assert!(s.part(&s.entries[1], &s.frame()).range.len() > 3);
    s.key(Key::PageDown);
    assert!(s.part(&s.entries[1], &s.frame()).range.start > 0);
    s.key(Key::Left);
    assert_eq!(s.part(&s.entries[1], &s.frame()).range, 0..3);
}

#[test]
fn manual_changes_survive_the_other_scene_table_and_a_full_cycle() {
    use KeyCode::*;
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    d.advance(70);
    for k in [
        Esc,
        Char('x'),
        F(2),
        Char('a'),
        Char('m'),
        Char('s'),
        Enter,
        Enter,
        Char('i'),
        Down,
        Down,
        Down,
    ] {
        press(&mut d, k);
    }
    assert_eq!(d.current.history().focused_child(), Some("ams"));
    assert_eq!(d.current.result(), 3);
    let table = screen(&mut d, 80, 24);
    assert!(
        table.contains("503 timeout") && table.contains("Esc  return"),
        "{table}"
    );
    for k in [Esc, Esc] {
        press(&mut d, k);
    }
    assert_eq!(d.current.editor.text(), "ams");
    press(&mut d, F(2));
    d.advance(200);
    assert_eq!(d.current.editor.text(), "Also check the xrelease build");
    assert_eq!(d.current.editor.cursor_byte(), 16);
    assert!(!d.current.plan_open());
    for k in [BackTab, Enter] {
        press(&mut d, k);
    }
    assert!(d.current.plan_open());
    press(&mut d, Char('d'));
    assert!(!d.current.has_plan());
}

#[test]
fn no_region_overlaps_or_loses_the_editor_at_tiny_sizes() {
    let mut d = Demo::new(Definition::session(), Theme::Light);
    d.advance(64);
    for (w, h) in [
        (1, 1),
        (3, 2),
        (8, 3),
        (23, 4),
        (40, 8),
        (49, 13),
        (100, 57),
    ] {
        screen(&mut d, w, h);
        let s = d.current.frame();
        assert_eq!(s.banner + s.body + s.plan + s.editor + s.help, h as usize);
        assert!(s.editor >= 1);
        if h >= 2 {
            assert!(s.body >= 1);
        }
        if h >= 3 {
            assert!(s.banner >= 1);
        }
        assert!(s.cap < s.body.max(1));
    }
    let before = d.current.frame();
    press(&mut d, KeyCode::F(6));
    assert_eq!(d.current.frame().body, before.body + 1);
    for percent in [60, 25, 40] {
        press(&mut d, KeyCode::F(7));
        assert_eq!(d.current.def.policy().window_percent, percent);
        let f = d.current.frame();
        assert_eq!(f.cap + 1, f.body * usize::from(percent) / 100);
    }
}

#[test]
fn pause_guide_ascii_and_restart_are_independent_of_text_input() {
    use KeyCode::*;
    let mut d = Demo::new(Definition::session(), Theme::Dark);
    press(&mut d, F(9));
    for t in [0, 17, 15, 12, 7, 14, 30, 17, 15, 26, 23, 12] {
        d.advance(t);
        let ascii = screen(&mut d, 100, 57);
        assert!(ascii.is_ascii(), "{ascii}");
    }
    press(&mut d, F(5));
    assert!(!d.advance(12));
    assert!(screen(&mut d, 100, 57).contains("PAUSED"));
    press(&mut d, F(10));
    assert!(screen(&mut d, 100, 57).contains("window_percent: 40"));
    press(&mut d, F(3));
    press(&mut d, F(8));
    assert_eq!(d.current.def.policy().preview_rows, 0);
    press(&mut d, F(11));
    press(&mut d, Esc);
    screen(&mut d, 100, 57);
    assert_eq!(d.current.size.0, 44);
    press(&mut d, F(4));
    assert!(d.advance(1));
    assert_eq!(d.current.tick, 1);
}

#[test]
fn invalid_docs_fail_closed() {
    let good = include_str!("../../../demos/layouts/session.yaml");
    for bad in [
        good.replace("version: 1", "version: 2"),
        good.replace("40", "101"),
        good.replace("40", "0"),
        good.replace("draft", "filter"),
        good.replace("draft", "command"),
        good.replace("events", "hosts").replace("draft", "filter"),
        format!("{good}\ncommand: hello"),
        format!("{good}\nversion: 1"),
    ] {
        assert!(Definition::parse(&bad, true).is_err(), "{bad}");
    }
}

mod replay;

mod runbook;

#[test]
fn the_live_host_uses_only_the_configured_actions_and_shows_their_keys() {
    use crate::{options::Options, Catalog};
    use KeyCode::*;
    let options = Options::parse(
        [
            "--item",
            "live_session",
            "--bind",
            "previous=k",
            "--bind",
            "next=j",
            "--bind",
            "toggle=o",
            "--bind",
            "back=q",
            "--bind",
            "history=Alt+h",
            "--bind",
            "submit=Ctrl+s",
            "--bind",
            "help=F12",
            "--bind",
            "pause=Ctrl+p",
            "--bind",
            "catalog=Alt+b",
            "--bind",
            "quit=Alt+x",
            "--bind",
            "theme=none",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    let mut catalog = Catalog::new(options);
    let d = catalog.live.as_mut().unwrap();
    d.advance(28);
    let initial = screen(d, 104, 46);
    assert!(initial.contains("F12 keys") && initial.contains("Ctrl+p pause"));
    assert!(!initial.contains("F10") && !initial.contains("F5 "));
    for key in [
        F(1),
        F(3),
        F(5),
        F(10),
        Char('j'),
        Char('k'),
        Char('q'),
        Char('o'),
        Tab,
        Enter,
    ] {
        press(d, key);
    }
    assert_eq!(d.current.editor.text(), "jkqo");
    assert!(!d.guide && !d.paused && d.theme == Theme::Dark);
    assert!(screen(d, 112, 48).contains("Ctrl+s send"));
    d.handle(KeyEvent::new(Char('p'), KeyModifiers::CONTROL));
    assert!(d.paused);
    d.handle(KeyEvent::new(Char('h'), KeyModifiers::ALT));
    assert_eq!(d.current.focus(), Focus::History);
    for k in [Enter, Char(' '), Esc] {
        press(d, k);
    }
    assert_eq!(d.current.focus(), Focus::History);
    assert!(!d.current.history().reading("startup").unwrap().expanded);
    press(d, Char('o'));
    assert!(d.current.history().reading("startup").unwrap().expanded);
    press(d, F(12));
    let guide = screen(d, 112, 52);
    for label in ["Alt+h", "Alt+b", "Ctrl+s", "Alt+x", "q to return"] {
        assert!(guide.contains(label), "{label}: {guide}");
    }
    assert!(!guide.contains("Shift+Tab Previous") && !guide.contains("F10 "));
    press(d, Esc);
    assert!(d.guide);
    press(d, Char('q'));
    press(d, Char('q'));
    assert_eq!(d.current.focus(), Focus::Input);
    assert!(!catalog.handle(KeyEvent::new(Char('c'), KeyModifiers::CONTROL)));
    assert!(catalog.handle(KeyEvent::new(Char('x'), KeyModifiers::ALT)));
    assert!(!catalog.handle(KeyEvent::new(Char('b'), KeyModifiers::ALT)));
    assert!(catalog.live.is_none());
}

#[test]
fn shortcut_errors_are_actionable_and_swaps_and_aliases_are_order_independent() {
    use crate::options::Options;
    for bad in [
        "unknown=j",
        "help",
        "toggle=F42",
        "next=Ctrl+many",
        "quit=F1",
        "quit=Meta++",
        "back=",
    ] {
        let err = Options::parse(["--bind", bad].map(str::to_owned)).unwrap_err();
        assert!(err.contains(bad.split('=').next().unwrap()), "{err}");
    }
    let opts = Options::parse(
        [
            "--bind",
            "next=Shift+Tab",
            "--bind",
            "previous=Tab,k",
            "--bind",
            "help=Alt+F2",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    let mut d = Demo::new(Definition::deployment(), Theme::Light).with_keys(opts.live_keys);
    d.advance(10);
    press(&mut d, KeyCode::Char('k'));
    let prev = d.current.history().selected_id().unwrap().to_owned();
    d.handle(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
    assert_ne!(d.current.history().selected_id(), Some(prev.as_str()));
    press(&mut d, KeyCode::Tab);
    assert_eq!(d.current.history().selected_id(), Some(prev.as_str()));
    d.handle(KeyEvent::new(KeyCode::F(2), KeyModifiers::ALT));
    assert!(d.guide && d.current.def.hosts());
}

#[test]
fn terminal_spellings_and_aliases_keep_modifier_and_focus_boundaries() {
    use super::keys::Shortcut as S;
    use ratatui::crossterm::event::KeyEventKind;
    use KeyCode::*;
    let keys = Shortcuts::parse(&[
        "pause=Ctrl+P",
        "next=Plus,Comma,Shift+j",
        "previous=BackTab",
        "theme=none",
    ])
    .unwrap();
    let control_p = KeyEvent::new(Char('p'), KeyModifiers::CONTROL);
    assert_eq!(keys.resolve(control_p, true), Some(S::Pause));
    assert_eq!(
        keys.resolve(
            KeyEvent {
                kind: KeyEventKind::Release,
                ..control_p
            },
            true
        ),
        None
    );
    for ch in ['+', ',', 'J'] {
        let event = KeyEvent::new(Char(ch), KeyModifiers::NONE);
        assert_eq!(keys.resolve(event, false), Some(S::Browse(Key::Tab)));
        assert_eq!(keys.resolve(event, true), Some(S::Edit(Key::Char(ch))));
    }
    assert_eq!(keys.label(S::Theme), "off");
    assert_eq!(
        keys.resolve(KeyEvent::new(Char('j'), KeyModifiers::SHIFT), false),
        Some(S::Browse(Key::Tab))
    );
    assert!(Shortcuts::parse(&["pause=Ctrl+Ctrl+P"]).is_err());
    assert!(Shortcuts::parse(&["submit=F10"]).is_err());
    assert!(Shortcuts::parse(&["pause=Enter"]).is_err());
    assert!(Shortcuts::parse(&["toggle=Space", "open=Enter"]).is_ok());
}

mod editor;
