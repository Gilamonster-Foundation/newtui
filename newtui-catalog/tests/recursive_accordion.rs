//! Drive the recursive example through the same catalog keys as a reader.
use newtui_catalog::{options::Options, Catalog};
use ratatui::{
    backend::TestBackend,
    crossterm::event::{
        KeyCode::{self, *},
        KeyEvent, KeyModifiers,
    },
    Terminal,
};

fn render(host: &mut Catalog) -> String {
    let mut terminal = Terminal::new(TestBackend::new(104, 59)).unwrap();
    terminal.draw(|f| host.render(f)).unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .chunks(104)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn play(host: &mut Catalog, keys: &[KeyCode]) -> String {
    let mut frame = render(host);
    for &code in keys {
        assert!(!host.handle(KeyEvent::new(code, KeyModifiers::NONE)));
        frame = render(host);
    }
    frame
}

#[test]
fn search_launch_and_return_preserve_the_original_accordion() {
    let mut host = Catalog::default();
    for c in "/recursive".chars() {
        assert!(!host.handle(KeyEvent::new(Char(c), KeyModifiers::NONE)));
    }
    let found = play(&mut host, &[Enter]);
    assert!(
        found.contains("Accordion") && found.contains("recursive"),
        "{found}"
    );
    assert!(play(&mut host, &[Char('c')]).contains("Recursive Accordion"));
    assert!(play(&mut host, &[Esc]).contains("LIVE CATALOG"));
    assert!(play(&mut host, &[Enter]).contains("Integration tests"));
    assert!(play(&mut host, &[Char('c'), Char('i'), Char('i'), Right]).contains("Full rollout"));
    assert!(play(&mut host, &[F(1)]).contains("LIVE CATALOG"));
    assert!(play(&mut host, &[Char('c')]).contains("Full rollout"));
    assert!(play(&mut host, &[F(4)]).contains("Traffic share"));
    assert!(play(&mut host, &[Char('q')]).contains("LIVE CATALOG"));
}

#[test]
fn direct_launch_drives_real_documents_and_clock_without_leaking_input() {
    let options = Options::parse(["--item", "recursive_accordion"].map(String::from)).unwrap();
    let mut host = Catalog::new(options);
    let frame = render(&mut host);
    assert!(frame.contains("Canary checklist") && frame.contains("Egress"));
    assert!(!host.advance(0));
    assert!(host.advance(2));
    assert_ne!(frame, render(&mut host));
    play(&mut host, &[Char('p'), Char('i'), Tab, Char('i')]);
    assert!(!host.advance(2));
    assert!(!host.handle(KeyEvent::new(Char('e'), KeyModifiers::CONTROL)));
    let edit = play(
        &mut host,
        &[Char('c'), Char('q'), Char('p'), Char('/'), Delete],
    );
    assert!(edit.contains("cqp/ Canary checklist"), "{edit}");
    let back = play(&mut host, &[Esc, Esc, Esc]);
    assert!(back.contains("LIVE CATALOG"));
    assert!(play(&mut host, &[Char('c')]).contains("cqp/ Canary checklist"));
    assert!(host.handle(KeyEvent::new(Char('c'), KeyModifiers::CONTROL)));
}
