use newtui::components::dialer::{Dialer, DialerCatalog, DialerResult, DialerSpec, DialerStop};
use newtui::{
    properties, Component, Explorer, Flow, Key, Named, Observation, PropertyOutcome, Tone,
};

fn spacing() -> DialerCatalog {
    DialerCatalog::new([
        DialerStop::new("compact", "Compact"),
        DialerStop::new("mid", "Comfortable"),
        DialerStop::new("wide", "Spacious"),
    ])
    .unwrap()
}

fn density() -> Dialer {
    Dialer::new(
        DialerSpec::new("density", "Density", "spacing"),
        spacing(),
        Some("mid".into()),
        None,
    )
}

#[test]
fn identical_definition_standalone_and_embedded_has_one_owner_for_apply() {
    let mut solo = density();
    let mut child = solo.clone();
    assert_eq!(solo.handle(Key::Right), Flow::Stay);
    assert!(child.step(Key::Right));
    assert_eq!(child.fingerprint(), solo.fingerprint());
    assert_eq!(child.current_id(), Some("mid"));
    assert_eq!(child.candidate_id(), Some("wide"));
    assert_eq!(child.position(), Some(3));
    for key in [
        Key::Tab,
        Key::BackTab,
        Key::Up,
        Key::Down,
        Key::Char('1'),
        Key::Enter,
        Key::Esc,
        Key::Other,
    ] {
        assert!(!child.step(key));
        assert_eq!(child.result(), None);
    }
    assert_eq!(solo.handle(Key::Enter), Flow::Close(true));
    assert_eq!(solo.result(), Some(&DialerResult::Accepted("wide".into())));
    assert_eq!(solo.handle(Key::Enter), Flow::Stay);
    assert!(!solo.step(Key::Left));
    child.discard();
    assert_eq!(child.candidate_id(), Some("mid"));
    assert_eq!(child.result(), None);
}

fn gap() -> DialerCatalog {
    DialerCatalog::new([
        DialerStop::new("a", "Low"),
        DialerStop {
            disabled: Some("unavailable".into()),
            ..DialerStop::new("b", "Medium")
        },
        DialerStop::new("c", "High"),
    ])
    .unwrap()
}

#[test]
fn digit_positions_count_disabled_slots_but_cannot_select_them() {
    let mut dial = Dialer::new(
        DialerSpec {
            digits: true,
            ..DialerSpec::new("x", "X", "letters")
        },
        gap(),
        Some("a".into()),
        Some("c".into()),
    );
    assert_eq!(dial.position(), Some(3));
    assert_eq!(dial.stops()[1].disabled.as_deref(), Some("unavailable"));
    assert!(dial.can_left() && !dial.can_right());
    for _ in 0..10 {
        assert_eq!(dial.handle(Key::Left), Flow::Stay);
    }
    assert_eq!(dial.candidate_id(), Some("a"));
    assert!(!dial.can_left() && dial.can_right());
    for c in ['0', '2', '4', '9', 'x'] {
        assert!(!dial.step(Key::Char(c)));
        assert_eq!(dial.candidate_id(), Some("a"));
    }
    assert!(dial.step(Key::Char('3')));
    for _ in 0..10 {
        dial.handle(Key::Right);
    }
    assert_eq!(dial.candidate_id(), Some("c"));
    assert_eq!(dial.result(), None);
    assert_eq!(dial.handle(Key::Esc), Flow::Close(false));
    assert_eq!(dial.candidate_id(), Some("a"));
    assert_eq!(dial.result(), Some(&DialerResult::Cancelled));
}

#[test]
fn invalid_inputs_wait_for_deliberate_selection() {
    assert!(
        DialerCatalog::new([DialerStop::new("x", "One"), DialerStop::new("x", "Two")]).is_err()
    );
    for catalog in [
        DialerCatalog::default(),
        DialerCatalog::new([gap().choices()[1].clone()]).unwrap(),
    ] {
        let mut d = Dialer::new(
            DialerSpec::new("a", "A", "c"),
            catalog,
            Some("b".into()),
            None,
        );
        assert!(d.disabled() && !d.valid());
        assert!(d.message().is_some());
        for key in [Key::Left, Key::Right, Key::Char('1'), Key::Enter] {
            assert_eq!(d.handle(key), Flow::Stay);
            assert_eq!(d.candidate_id(), None);
        }
        assert_eq!(d.handle(Key::Esc), Flow::Close(false));
    }
    for id in [None, Some("absent".into()), Some("b".into())] {
        let mut d = Dialer::new(DialerSpec::new("a", "A", "c"), gap(), id, None);
        assert_eq!(d.handle(Key::Enter), Flow::Stay);
        assert!(!d.valid());
        d.step(Key::Right);
        assert_eq!(d.candidate_id(), Some("a"));
    }
    let single = DialerCatalog::new([DialerStop::new("mid", "Only")]).unwrap();
    let mut d = density();
    d.refresh(single);
    assert!(!d.disabled() && d.valid());
    assert!(!d.can_left() && !d.can_right());
    let text = d.plain_text(40);
    assert!(!text.contains(['←', '→']));
    assert_eq!(d.handle(Key::Enter), Flow::Close(true));
}

// GUARD: invalidating_a_draft_never_selects_another_stop
#[test]
fn invalidating_a_draft_never_selects_another_stop() {
    let mut d = density();
    d.step(Key::Right);
    let mut reordered = spacing().choices().to_vec();
    reordered.reverse();
    d.refresh(DialerCatalog::new(reordered.clone()).unwrap());
    assert_eq!(d.position(), Some(1));
    assert_eq!(d.candidate_id(), Some("wide"));
    reordered[0].disabled = Some("sold out".into());
    d.refresh(DialerCatalog::new(reordered).unwrap());
    assert!(d.message().unwrap().contains("sold out"));
    assert_eq!(d.handle(Key::Enter), Flow::Stay);
    d.refresh(spacing());
    assert!(!d.valid());
    assert_eq!(d.message(), Some("Choose a value"));
    d.step(Key::Left);
    assert_eq!(d.candidate_id(), Some("wide"));
    d.refresh(gap());
    assert!(d.message().unwrap().contains("wide"));
    assert_eq!(d.handle(Key::Enter), Flow::Stay);
    assert_eq!(d.candidate_id(), None);
    d.step(Key::Right);
    assert_eq!(d.candidate_id(), Some("a"));
}

// GUARD: unfocused_drafts_with_identical_labels_keep_their_identity
#[test]
fn unfocused_drafts_with_identical_labels_keep_their_identity() {
    let catalog =
        DialerCatalog::new([DialerStop::new("a", "Same"), DialerStop::new("b", "Same")]).unwrap();
    let spec = DialerSpec::new("first", "Mode", "modes");
    let mut one = Dialer::new(spec.clone(), catalog.clone(), Some("a".into()), None);
    let mut two = Dialer::new(spec, catalog, Some("a".into()), None);
    one.step(Key::Right);
    one.set_focused(false);
    two.set_focused(false);
    assert!(!one.focused());
    let fp = one.fingerprint();
    for key in [Key::Left, Key::Char('1'), Key::Enter, Key::Esc] {
        assert_eq!(one.handle(key), Flow::Stay);
        assert!(!one.step(key));
    }
    assert_eq!(one.fingerprint(), fp);
    assert_ne!(one.fingerprint(), two.fingerprint());
    assert_eq!(one.candidate_id(), Some("b"));
    assert_eq!(two.candidate_id(), Some("a"));
    one.set_focused(true);
    assert!(one.can_left());
    assert!(one.step(Key::Left));
    assert_eq!(one.candidate_id(), Some("a"));
}

#[test]
fn wide_narrow_and_ascii_rows_are_the_same_cells_seen_by_the_host() {
    let mut d = density();
    let normal = d.plain_text(40);
    assert!(
        normal.starts_with("› Density  ← ■■□ →  Comfortable"),
        "{normal}"
    );
    d.step(Key::Right);
    let end = d.plain_text(40);
    assert!(end.contains("■■■"));
    assert_eq!(
        normal.split_once("Comfortable").unwrap().0.chars().count(),
        end.split_once("Spacious").unwrap().0.chars().count()
    );
    d.set_focused(false);
    let quiet = d.output(40);
    assert_eq!(quiet.lines[0].runs[0].tone, Tone::Muted);
    assert!(!quiet.lines[0].text().contains(['›', '←', '→']));
    d.set_focused(true);
    d.discard();
    assert!(d.plain_text(18).contains("2/3 Comfortable"));
    for width in 18..40 {
        let mut compact = d.clone();
        let labeled = compact.plain_text(width).contains("Density");
        compact.step(Key::Left);
        assert_eq!(
            compact.plain_text(width).contains("Density"),
            labeled,
            "width {width}"
        );
    }
    let ascii = Dialer::new(
        DialerSpec {
            ascii: true,
            ..d.spec().clone()
        },
        spacing(),
        Some("mid".into()),
        None,
    );
    assert!(ascii
        .plain_text(48)
        .starts_with("> Density  < ##. >  Comfortable"));
    assert!(ascii.view().footer.is_ascii());
    for width in 0..50 {
        for instance in [&ascii, &d] {
            let out = instance.output(width);
            out.validate(width, 1).unwrap();
            assert_eq!(out.lines[0].text(), instance.plain_text(width));
            #[cfg(feature = "ratatui")]
            assert_eq!(
                newtui::ratatui_lines(&out, |_| Default::default())[0].to_string(),
                instance.plain_text(width)
            );
        }
    }
}

#[test]
fn digits_do_not_limit_the_number_of_stops() {
    let mut d = Dialer::new(
        DialerSpec {
            digits: true,
            ..DialerSpec::new("depth", "Depth", "levels")
        },
        DialerCatalog::new((1..=12).map(|n| DialerStop::new(n.to_string(), format!("Level {n}"))))
            .unwrap(),
        None,
        None,
    );
    assert!(!d.step(Key::Char('0')));
    assert!(d.step(Key::Char('9')));
    assert_eq!(d.position(), Some(9));
    for _ in 0..8 {
        d.step(Key::Right);
    }
    assert_eq!(d.candidate_id(), Some("12"));
    assert_eq!(d.summary(14), "12/12 Level 12");
    assert_eq!(d.result(), None);
}

// GUARD: bounded_dialers_exhaust_every_stop_mask
#[test]
fn bounded_dialers_exhaust_every_stop_mask() {
    let valid_apply = Named::new(
        "only Enter applies a resolved choice",
        |obs: &Observation<'_>| match obs {
            Observation::Transition {
                key, from, flow, ..
            } => {
                let valid = from.rows[0].note.is_empty();
                if (*flow == Flow::Close(true)) != (*key == Key::Enter && valid) {
                    PropertyOutcome::Violated("invalid acceptance".into())
                } else {
                    PropertyOutcome::Held
                }
            }
            _ => PropertyOutcome::NotApplicable,
        },
    );
    let mut keys = Key::navigation();
    keys.extend([
        Key::Other,
        Key::Tab,
        Key::BackTab,
        Key::Char('0'),
        Key::Char('1'),
        Key::Char('2'),
        Key::Char('3'),
        Key::Char('4'),
    ]);
    for n in 0..=3 {
        for mask in 0..(1 << n) {
            let catalog = DialerCatalog::new((0..n).map(|i| DialerStop {
                disabled: (mask & (1 << i) != 0).then(|| "blocked".into()),
                ..DialerStop::new(i.to_string(), "same")
            }))
            .unwrap();
            for current in [None, Some("0".to_owned())] {
                for digits in [false, true] {
                    let report = Explorer::new(keys.clone()).explore(
                        || {
                            Dialer::new(
                                DialerSpec {
                                    digits,
                                    ..DialerSpec::new("field", "Field", "source")
                                },
                                catalog.clone(),
                                current.clone(),
                                None,
                            )
                        },
                        &[
                            &properties::escape_always_closes_without_applying(),
                            &properties::only_adjustable_rows_move(),
                            &valid_apply,
                        ],
                    );
                    assert!(report.exhausted && report.is_clean(), "{report}");
                }
            }
        }
    }
}
