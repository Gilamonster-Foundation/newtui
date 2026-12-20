use super::*;

fn launch(preset: &str) -> Demo {
    let options = crate::options::Options::parse(
        [
            "--item",
            "live_session",
            "--editor",
            preset,
            "--bind",
            "history=Alt+h",
            "--bind",
            "submit=Ctrl+s",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    crate::Catalog::new(options).live.unwrap()
}

fn type_keys(d: &mut Demo, keys: &str) {
    for c in keys.chars() {
        press(d, KeyCode::Char(c));
    }
}

fn control(d: &mut Demo, c: char) {
    d.handle(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
}

#[test]
fn vi_prompt_defers_to_history_then_restores_a_pending_operator() {
    use KeyCode::*;
    let mut d = launch("vi");
    press(&mut d, Esc);
    assert!(d.tour);
    assert!(!d.paste("disabled"));
    d.advance(story::READY);
    assert!(d.paste("red green blue"));
    press(&mut d, Esc);
    type_keys(&mut d, "0d");
    assert!(d.current.editor.pending());
    d.handle(KeyEvent::new(Char('h'), KeyModifiers::ALT));
    assert_eq!(d.current.focus(), Focus::History);
    press(&mut d, Right);
    assert!(!d.paste("ignored"));
    screen(&mut d, 43, 12);
    press(&mut d, Esc);
    assert!(d.current.editor.pending());
    type_keys(&mut d, "w");
    assert_eq!(d.current.editor.text(), "green blue");
    assert!(screen(&mut d, 98, 30).contains("vi NORMAL"));
    type_keys(&mut d, ":wq");
    assert!(screen(&mut d, 98, 30).contains(":wq"));
    press(&mut d, Enter);
    assert!(!d.current.editor.confirming());
    control(&mut d, 's');
    assert!(d.current.editor.confirming());
    assert!(screen(&mut d, 98, 30).contains("[y/N]"));
    press(&mut d, Char('n'));
    assert_eq!(d.current.editor.text(), "green blue");
    type_keys(&mut d, ":w");
    control(&mut d, 's');
    assert_eq!(d.current.editor.text(), "");
    assert!(screen(&mut d, 98, 30).contains("green blue"));
}

#[test]
fn each_demo_mount_keeps_its_own_editor_across_swaps_and_replay() {
    use KeyCode::*;
    for preset in ["emacs", "nano", "vi"] {
        let mut d = launch(preset);
        d.advance(story::READY);
        type_keys(&mut d, "prompt");
        if preset == "vi" {
            press(&mut d, Esc);
        } else {
            control(&mut d, 'a');
            type_keys(&mut d, "my ");
        }
        let before = snapshot(&d.current.editor);
        press(&mut d, F(2));
        assert!(d.paste("am\r\ns"));
        assert_eq!(d.current.editor.text(), "am s");
        assert_eq!(d.current.editor.lines().len(), 1);
        control(&mut d, 'u');
        type_keys(&mut d, "ams");
        assert!(screen(&mut d, 95, 26).contains("Amsterdam"));
        press(&mut d, F(2));
        assert_eq!(snapshot(&d.current.editor), before);
        press(&mut d, F(4));
        assert_eq!(d.current.editor.edit(), before.2);
        d.advance(story::READY);
        if preset == "vi" {
            press(&mut d, Esc);
            assert!(screen(&mut d, 95, 26).contains("vi NORMAL"));
        } else {
            control(&mut d, if preset == "nano" { 'g' } else { 'h' });
            assert!(screen(&mut d, 110, 32).contains(preset));
        }
    }
    assert!(
        crate::options::Options::parse(["--editor", "bad"].map(str::to_owned))
            .unwrap_err()
            .contains("bad")
    );
}

/// A form mounts three independent editors. Focus and the selected preset
/// stay local even while the session reflows in the adjacent pane.
#[test]
fn embedded_form_routes_only_to_the_selected_child() {
    use KeyCode::*;
    let opts = crate::options::Options::parse(
        [
            "--item",
            "editor",
            "--bind",
            "fields=F12",
            "--bind",
            "mode=Ctrl+p",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    let mut catalog = crate::Catalog::new(opts);
    let d = catalog.live.as_mut().unwrap();
    let large = screen(d, 118, 36);
    for phrase in [
        "Session",
        "Deployment draft",
        "emacs",
        "nano",
        "vi INSERT",
        "Ctrl+p",
        "F12",
    ] {
        assert!(large.contains(phrase), "{phrase}: {large}");
    }
    control(d, 'u');
    assert!(d.paste(
        "eu
west"
    ));
    press(d, Tab);
    control(d, 'u');
    type_keys(d, "canary");
    press(d, Tab);
    control(d, 'u');
    assert!(d.paste(
        "one two
three"
    ));
    press(d, Esc);
    type_keys(d, "gg0dw");
    let narrow = screen(d, 45, 17);
    for phrase in ["eu west", "canary", "two", "three", "vi NORMAL"] {
        assert!(narrow.contains(phrase), "{phrase}: {narrow}");
    }
    for w in [0, 1, 13, 48, 92, 120] {
        for h in [1, 4, 10, 13, 22] {
            screen(d, w.max(1), h);
        }
    }
    control(d, 'p');
    let changed = screen(d, 105, 29);
    assert_eq!(changed.matches("emacs").count(), 2, "{changed}");
    assert!(changed.contains("two"));
    press(d, BackTab);
    press(d, Left);
    type_keys(d, "X");
    assert!(screen(d, 88, 26).contains("canarXy"));
    assert!(d.current.editor.text().is_empty());
    press(d, F(12));
    let closed = screen(d, 104, 36);
    assert!(!closed.contains("Deployment draft") && closed.contains("F12 fields"));
    press(d, F(12));
    assert!(screen(d, 114, 32).contains("canarXy"));
}
