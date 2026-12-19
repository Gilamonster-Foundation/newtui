use super::*;
use newtui::Key::*;
use ratatui::{backend::TestBackend, Terminal};

fn screen(demo: &mut Demo, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| demo.draw(f)).unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .chunks(usize::from(width))
        .map(|cells| cells.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn play(demo: &mut Demo, keys: &[Key]) -> String {
    let mut frame = screen(demo, 104, 59);
    for &key in keys {
        assert!(!demo.key(key));
        frame = screen(demo, 104, 59);
    }
    frame
}

const IN: Key = Char('i');

#[test]
fn form_reflows_and_remembers_hidden_fields_through_two_folds() {
    let mut demo = Demo::new();
    let all = play(&mut demo, &[]);
    for label in [
        "Strategy",
        "Traffic share",
        "Canary checklist",
        "C07",
        "Inbound",
        "Outbound",
    ] {
        assert!(all.contains(label), "{label}\n{all}");
    }
    let full = play(&mut demo, &[IN, IN, Right]);
    assert!(full.contains("Full rollout"));
    assert!(!full.contains("Traffic share"));
    let folded = play(&mut demo, &[Esc, Enter, Esc, Enter]);
    assert!(!folded.contains("Strategy"));
    assert!(!folded.contains("Canary checklist"));
    assert!(folded.contains("C07"));
    let restored = play(&mut demo, &[Enter, IN, Enter, IN]);
    assert!(!restored.contains("Traffic share"));
    let changed = play(&mut demo, &[Left, Tab, Right, Enter]);
    assert!(
        changed.contains("Traffic share") && changed.contains("25%"),
        "{changed}"
    );
}

#[test]
fn escape_unwinds_one_owner_at_a_time_and_preserves_document_edits() {
    let mut demo = Demo::new();
    let doc = play(
        &mut demo,
        &[IN, Tab, IN, Tab, Ctrl('e'), Char('q'), Char('p'), Char('i')],
    );
    assert!(doc.contains("qpi"), "{doc}");
    let folded = play(&mut demo, &[Esc, Enter, Esc, Enter]);
    assert!(!folded.contains("qpi"));
    let restored = play(&mut demo, &[Enter, IN, Enter, IN]);
    assert!(restored.contains("qpi"));
    assert!(play(&mut demo, &[Ctrl('e'), Tab]).contains("Canary checklist"));
}

#[test]
fn nested_charts_stay_folded_during_updates_and_resize() {
    let mut demo = Demo::new();
    let before = play(&mut demo, &[Tab, IN, Tab, IN, Enter]);
    assert!(!before.contains("Ingress"));
    assert!(before.contains("Egress"));
    demo.advance(2);
    let after = screen(&mut demo, 104, 59);
    assert_ne!(before, after);
    assert!(!after.contains("Ingress"));
    for (w, h) in [(80, 24), (42, 15), (19, 10)] {
        let compact = screen(&mut demo, w, h);
        assert!(compact.contains("Inbound"), "{compact}");
    }
    assert!(play(&mut demo, &[Enter]).contains("Ingress"));
    let paused = play(&mut demo, &[Char('p')]);
    demo.advance(2);
    assert_eq!(paused, screen(&mut demo, 104, 59));
    for (w, h) in [(1, 1), (2, 3), (8, 4), (5, 18), (104, 59)] {
        screen(&mut demo, w, h);
    }
}

/// A transient zero-height viewport must not eject a focused editor.
#[test]
fn focus_survives_a_temporarily_hidden_pane() {
    let mut demo = Demo::new();
    play(&mut demo, &[IN, Tab, IN, Ctrl('e')]);
    screen(&mut demo, 1, 1);
    let shown = play(&mut demo, &[Char('x'), Char('y')]);
    assert!(shown.contains("xy# Canary checklist"));
}

/// The picker must see ordinary letters, including the pause and quit keys.
#[test]
fn search_is_local_and_settings_drive_the_simulation_only_on_apply() {
    let mut demo = Demo::new();
    let filtered = play(&mut demo, &[IN, IN, Right, Tab, Char('p'), Char('q')]);
    assert!(filtered.contains("pq"));
    assert!(!demo.sim.paused);
    assert_eq!(demo.sim.share, 10);
    let changed = play(
        &mut demo,
        &[
            Backspace,
            Backspace,
            Char('e'),
            Char('a'),
            Char('s'),
            Char('t'),
            Enter,
        ],
    );
    assert_eq!(demo.sim.share, 100);
    assert_eq!(demo.sim.site, "east");
    assert!(changed.contains("100% traffic"));
    assert!(play(&mut demo, &[IN, Left]).contains("Traffic share"));
}
