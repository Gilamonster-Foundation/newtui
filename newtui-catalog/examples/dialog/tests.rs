use super::*;
use event::{KeyCode, KeyEvent, KeyModifiers};
use newtui::interface::scrollbar::Axis;
use ratatui::{backend::TestBackend, Terminal};

fn host(args: &[&str]) -> Host {
    let keys = Controls::parse(args.iter().map(|s| s.to_string()))
        .unwrap()
        .unwrap();
    Host::new(
        keys,
        documents::read(LAYOUT, Format::Yaml, &bindings()).unwrap(),
    )
    .unwrap()
}

fn screen(h: &mut Host, w: u16, rows: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, rows)).unwrap();
    let mut rt = runtime(h.layout.clone());
    let mut d = h.open(&mut rt).unwrap();
    let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
    term.draw(|f| {
        project(&mut d, &texts, paint::area(f.area()));
        paint::page(f, h, d.runtime(), Some((&d, &texts)));
    })
    .unwrap();
    let screen = term.backend().buffer();
    (0..rows)
        .map(|y| (0..w).map(|x| screen[(x, y)].symbol()).collect::<String>())
        .collect()
}

/// #83. A compact header previously wrote its key legend into the first accordion row.
#[test]
fn compact_banner_does_not_share_a_row_with_the_activity() {
    let mut h = host(&[]);
    h.change(Action::Place);
    h.change(Action::Mode);
    let rows = screen(&mut h, 52, 16);
    let header = rows
        .iter()
        .find(|s| s.contains("Prepare runbook update"))
        .unwrap();
    assert!(header.trim_end().ends_with("Review"), "{header}");
}

#[test]
fn the_example_paints_both_text_formats_and_passes_typed_answers_to_the_host() {
    let mut h = host(&[]);
    let rows = screen(&mut h, 100, 40).join("\n");
    assert!(rows.contains("ops/rollback.md"));
    assert!(!rows.contains("**ops/rollback.md**"));
    assert!(rows.contains("01  # Roll back the canary"));
    let mut rt = runtime(h.layout.clone());
    let mut d = h.open(&mut rt).unwrap();
    let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
    project(
        &mut d,
        &texts,
        Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 40,
        },
    );
    let area = d.view().unwrap().buttons[2].area;
    let step = d.click(area.x, area.y);
    h.receive(step, None, d.runtime());
    assert_eq!(h.outcome.as_deref(), Some("Completed(Apply)"));
}

#[test]
fn a_custom_shortcut_replaces_the_original_in_help_and_routing() {
    let h = host(&["--bind", "accept=y", "--bind", "close=q"]);
    assert_eq!(h.keys.hint(Command::Accept), "'y'");
    assert_eq!(h.keys.map.get(&newtui::Key::Enter), None);
    assert_eq!(
        h.keys.map.get(&newtui::Key::Char('q')),
        Some(&Command::Close)
    );
    assert!(Controls::parse(["--bind".into(), "close=Enter".into()].into_iter()).is_err());
}

#[test]
fn clicking_the_draft_only_edits_it_in_nonmodal_mode() {
    let mut h = host(&[]);
    for modal in [true, false] {
        if !modal {
            h.change(Action::Mode);
        }
        let mut rt = runtime(h.layout.clone());
        let mut d = h.open(&mut rt).unwrap();
        let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
        project(
            &mut d,
            &texts,
            Rect {
                x: 0,
                y: 0,
                width: 100,
                height: 35,
            },
        );
        let field = paint::draft_area(d.runtime());
        let pointer = event::MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: field.x,
            row: field.y,
            modifiers: KeyModifiers::NONE,
        };
        let step = h.mouse(&mut d, pointer);
        h.receive(step, None, d.runtime());
        let k = KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE);
        let step = d.key(newtui::Key::Char('z'), &h.keys.map);
        h.receive(step, Some(k), d.runtime());
        assert_eq!(h.draft.text().contains('z'), !modal);
    }
}

#[test]
fn rendering_an_extremely_small_viewport_is_safe() {
    let mut h = host(&[]);
    for (w, r) in [(1, 1), (2, 2), (3, 3), (5, 8), (8, 4), (40, 6), (80, 12)] {
        let _ = screen(&mut h, w, r);
        h.change(Action::Place);
        let _ = screen(&mut h, w, r);
        h.change(Action::Place);
    }
}

/// #83. The painted thumb used to ignore a left drag on the border.
#[test]
fn dragging_the_preview_thumb_moves_the_preview_and_releases() {
    let mut h = host(&[]);
    let mut rt = runtime(h.layout.clone());
    let mut d = h.open(&mut rt).unwrap();
    let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
    let area = Rect {
        x: 0,
        y: 0,
        width: 102,
        height: 57,
    };
    project(&mut d, &texts, area);
    let plan = d.view().unwrap();
    let preview = plan.blocks[1];
    let x = plan.area.x + plan.area.width - 1;
    let y = plan.scrollbar(1, Axis::Vertical).unwrap().thumb();
    let bottom = preview.area.y + preview.area.height - 1;
    let left = MouseButton::Left;
    let mouse = |kind, column, row| event::MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    };
    // The user can drift into the text while holding the button.
    h.mouse(&mut d, mouse(MouseEventKind::Down(left), x, y));
    h.mouse(&mut d, mouse(MouseEventKind::Drag(left), x - 3, bottom));
    project(&mut d, &texts, area);
    assert_eq!(d.view().unwrap().blocks[1].row, preview.last_row);
    h.mouse(&mut d, mouse(MouseEventKind::Up(left), x, bottom));
    h.mouse(&mut d, mouse(MouseEventKind::Drag(left), x, y));
    project(&mut d, &texts, area);
    assert_eq!(d.view().unwrap().blocks[1].row, preview.last_row);
    assert_eq!(d.view().unwrap().blocks[0].row, 0);
}

/// #83. The host chooses its four glyphs, or gives the whole gutter to a track and thumb.
#[test]
fn the_host_can_replace_arrows_track_and_thumb_without_affecting_hit_testing() {
    for (args, chars) in [
        (&[][..], "▲▼▒▓"),
        (&["--scrollbar", "^v|#"][..], "^v|#"),
        (&["--scrollbar", ".@"][..], ".@"),
    ] {
        let mut h = host(args);
        let rows = screen(&mut h, 102, 57);
        let line = rows.iter().position(|s| s.contains("01  #")).unwrap();
        let first = if chars == ".@" {
            '@'
        } else {
            chars.chars().next().unwrap()
        };
        let x = rows[line].chars().position(|c| c == first).unwrap();
        let gutter = rows[line..line + 12]
            .iter()
            .map(|s| s.chars().nth(x).unwrap())
            .collect::<String>();
        assert_eq!(
            gutter,
            match chars {
                "▲▼▒▓" => "▲▓▒▒▒▒▒▒▒▒▒▼",
                "^v|#" => "^#|||||||||v",
                _ => "@...........",
            }
        );
    }
    for symbols in ["", "x", "abc", "^v|界", "\n@", "x\u{301}", "▓▓"] {
        assert!(Controls::parse(["--scrollbar".to_owned(), symbols.into()].into_iter()).is_err());
    }
}

/// #83. No hidden receipt actions can fire beneath a clipped result.
#[test]
fn the_receipt_has_no_invisible_button_when_the_terminal_is_too_short() {
    let h = host(&[]);
    let mut rt = runtime(h.layout.clone());
    rt.resize(Rect {
        x: 0,
        y: 0,
        width: 48,
        height: 4,
    });
    assert_eq!(paint::receipt_hit(&h, &rt, 2, 2), None);
}

/// #83. A press on the painted title originally left the window anchored.
/// The demo opts into movement with room in both the overlay and accordion.
#[test]
fn the_demo_moves_the_dialog_by_its_title_in_both_placements() {
    let mut h = host(&[]);
    for inline in [false, true] {
        if inline {
            h.change(Action::Place);
        }
        let mut rt = runtime(h.layout.clone());
        let mut d = h.open(&mut rt).unwrap();
        let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
        let viewport = Rect {
            x: 0,
            y: 0,
            width: 102,
            height: 57,
        };
        project(&mut d, &texts, viewport);
        let a = d.view().unwrap().area;
        let mouse = |kind, column, row| event::MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let left = MouseButton::Left;
        h.mouse(&mut d, mouse(MouseEventKind::Down(left), a.x + 5, a.y));
        h.mouse(&mut d, mouse(MouseEventKind::Drag(left), a.x + 8, a.y + 2));
        project(&mut d, &texts, viewport);
        h.mouse(&mut d, mouse(MouseEventKind::Up(left), a.x + 8, a.y + 2));
        let moved = d.view().unwrap();
        assert_eq!(
            moved.area,
            Rect {
                x: a.x + 3,
                y: a.y + 2,
                ..a
            }
        );
        let apply = moved.buttons[2].area;
        let step = h.mouse(&mut d, mouse(MouseEventKind::Down(left), apply.x, apply.y));
        assert_eq!(step, Step::Completed(Reply::Apply));
    }
}

/// #83. At the demo width line 09 loses its final three cells. Offer a
/// whole scrollbar between the preview and the answers, only on overflow.
#[test]
fn bottom_bar_tracks_the_unwrapped_preview_and_theme() {
    let mut h = host(&[]);
    let rows = screen(&mut h, 102, 57);
    let y = rows.iter().position(|s| s.contains("12  ")).unwrap() + 1;
    assert!(
        rows[y].contains(&format!("◀▓{}▶", "▒".repeat(82))),
        "{}",
        rows[y]
    );
    assert!(rows[y + 1].contains("Revise"));
    assert!(rows[y + 2].contains("Cols 1–85 / 88"));
    assert!(!rows[y + 2].contains('▶'));
    assert!(!screen(&mut h, 140, 57).join("\n").contains('▶'));
    h.change(Action::Wrap);
    assert!(!screen(&mut h, 102, 57).join("\n").contains('▶'));
    for (theme, track) in [
        (".@", format!("@{}", ".".repeat(84))),
        ("^v<>|#", format!("<#{}>", "|".repeat(82))),
    ] {
        let mut h = host(&["--scrollbar", theme]);
        assert!(screen(&mut h, 102, 57)[y].contains(&track));
    }
}

#[test]
fn pan_shortcuts_can_be_replaced_independently_of_the_bar() {
    let h = host(&["--bind", "pan-left=a", "--bind", "pan-right=d"]);
    assert_eq!(
        h.keys.map.get(&newtui::Key::Char('a')),
        Some(&Command::PanLeft)
    );
    assert_eq!(
        h.keys.map.get(&newtui::Key::Char('d')),
        Some(&Command::PanRight)
    );
    assert_eq!(h.keys.map.get(&newtui::Key::Ctrl('l')), None);
}

/// #83. A thumb drag must reach the clipped right edge of line 09 even
/// when the pointer moves outside the gutter. Keep the selected answer.
#[test]
fn horizontal_input_targets_only_the_overflowing_preview() {
    let mut h = host(&[]);
    let rows = screen(&mut h, 102, 57);
    let mut rt = runtime(h.layout.clone());
    let mut d = h.open(&mut rt).unwrap();
    let texts = d.spec().blocks.iter().map(body).collect::<Vec<_>>();
    let area = Rect {
        x: 0,
        y: 0,
        width: 102,
        height: 57,
    };
    project(&mut d, &texts, area);
    let preview = d.view().unwrap().blocks[1];
    let mouse = |kind, column, row, modifiers| event::MouseEvent {
        kind,
        column,
        row,
        modifiers,
    };
    let click = |ch: char| {
        let (y, x) = rows
            .iter()
            .enumerate()
            .find_map(|(y, line)| line.chars().position(|c| c == ch).map(|x| (y, x)))
            .unwrap();
        mouse(
            MouseEventKind::Down(MouseButton::Left),
            x as u16,
            y as u16,
            KeyModifiers::NONE,
        )
    };
    h.mouse(&mut d, click('▶'));
    assert_eq!(d.view().unwrap().blocks[1].column, 1);
    h.mouse(&mut d, click('◀'));
    assert_eq!(d.view().unwrap().blocks[1].column, 0);
    let (x, y) = (preview.area.x, preview.area.y + preview.area.height);
    let drag = |kind, column, row| mouse(kind, column, row, KeyModifiers::NONE);
    let left = MouseButton::Left;
    h.mouse(&mut d, drag(MouseEventKind::Down(left), x + 1, y));
    h.mouse(&mut d, drag(MouseEventKind::Drag(left), x + 2, y - 1));
    assert!(
        d.view().unwrap().blocks[1].column > 0,
        "a short drag must give feedback"
    );
    project(&mut d, &texts, area);
    let end = x + preview.area.width - 2;
    h.mouse(&mut d, drag(MouseEventKind::Drag(left), end, y + 1));
    h.mouse(&mut d, drag(MouseEventKind::Up(left), end, y + 1));
    h.mouse(&mut d, drag(MouseEventKind::Drag(left), x, y));
    assert_eq!(d.view().unwrap().blocks[1].column, preview.last_column);
    assert_eq!(d.view().unwrap().blocks[1].row, 0);
    h.mouse(&mut d, drag(MouseEventKind::Down(left), x + 1, y));
    assert_eq!(d.view().unwrap().blocks[1].column, 0);
    for (right, left, mods) in [
        (
            MouseEventKind::ScrollRight,
            MouseEventKind::ScrollLeft,
            KeyModifiers::NONE,
        ),
        (
            MouseEventKind::ScrollDown,
            MouseEventKind::ScrollUp,
            KeyModifiers::SHIFT,
        ),
    ] {
        h.mouse(&mut d, mouse(right, preview.area.x, preview.area.y, mods));
        project(&mut d, &texts, area);
        let p = d.view().unwrap();
        assert!(p.blocks[1].column > 0);
        assert_eq!(p.blocks[1].row, 0);
        assert_eq!(p.blocks[0].column, 0);
        h.mouse(&mut d, mouse(left, preview.area.x, preview.area.y, mods));
        assert_eq!(d.view().unwrap().blocks[1].column, 0);
    }
    assert_eq!(d.selected(), Some(0));
}
