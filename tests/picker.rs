use newtui::components::picker::{
    Picker, PickerAction, PickerCatalog, PickerChoice, PickerResult, PickerSpec,
};
use newtui::{properties, Component, Explorer, Flow, Key, Named, Observation, PropertyOutcome};

fn themes() -> PickerCatalog {
    PickerCatalog::new([
        PickerChoice::new("solar", "Solar"),
        PickerChoice::new("dusk", "Dusk"),
        PickerChoice::new("mist", "Mist"),
    ])
    .unwrap()
}

fn theme(catalog: PickerCatalog) -> Picker {
    let mut spec = PickerSpec::new("theme", "Theme", "themes");
    spec.viewport = 2;
    Picker::new(spec, catalog, Some("solar".into()), None)
}

#[test]
fn duplicate_ids_are_rejected_even_for_distinct_labels() {
    let err = PickerCatalog::new([PickerChoice::new("x", "One"), PickerChoice::new("x", "Two")])
        .unwrap_err();
    assert_eq!(err.0, "x");
}

/// A refresh under an active filter must still explain the lost ID (#56).
#[test]
fn removing_the_only_match_explains_the_change() {
    let mut p = theme(themes());
    p.browse(Key::Char('u'));
    p.refresh(PickerCatalog::new([PickerChoice::new("solar", "Solar")]).unwrap());
    let text = p.plain_text(48, 7);
    assert!(
        text.contains("No matches") && text.contains("dusk unavailable"),
        "{text}"
    );
    assert_eq!(p.handle(Key::Enter), Flow::Stay);
}

#[test]
fn menu_anchors_follow_focus_and_stack_above_a_single_bounded_list() {
    use newtui::components::picker::{picker_row, PickerField};
    let mut first = theme(themes());
    let second = Picker::new(
        PickerSpec::new("second", "Also", "themes"),
        themes(),
        Some("dusk".into()),
        None,
    );
    let draw = |a: &Picker, focus, width| {
        picker_row(
            &[
                PickerField::Picker(a),
                PickerField::Picker(&second),
                PickerField::Summary {
                    text: "Size 2/3",
                    width: 8,
                },
            ],
            focus,
            width,
            8,
            "Tab next  Esc collapse",
        )
    };
    let wide = draw(&first, 1, 60);
    let column = |s: String, needle: &str| s.split_once(needle).unwrap().0.chars().count();
    let anchor = column(wide.lines[0].text(), "› Also");
    assert_eq!(column(wide.lines[1].text(), "/"), anchor);
    first.browse(Key::Down);
    assert_eq!(
        column(draw(&first, 1, 60).lines[0].text(), "› Also"),
        anchor
    );
    let narrow = draw(&first, 1, 24);
    narrow.validate(24, 8).unwrap();
    let text: Vec<_> = narrow.lines.iter().map(|line| line.text()).collect();
    assert!(
        text[0].contains("Theme Dusk")
            && text[1].contains("› Also Dusk")
            && text[2].contains("Size")
    );
    assert_eq!(
        text.iter()
            .filter(|line| line.trim_start().starts_with('/'))
            .count(),
        1
    );
    assert!(text[3].starts_with('/') && text[7].contains("Esc collapse"));
}

#[test]
fn empty_missing_and_disabled_choices_never_default_to_a_neighbor() {
    let mut disabled = PickerChoice::new("solar", "Solar");
    disabled.disabled = Some("offline".into());
    for catalog in [
        PickerCatalog::default(),
        PickerCatalog::new([disabled]).unwrap(),
        PickerCatalog::new([PickerChoice::new("other", "Other")]).unwrap(),
    ] {
        let mut p = theme(catalog);
        assert!(p.message().is_some());
        assert!(!p.valid());
        assert_eq!(p.handle(Key::Enter), Flow::Stay);
        assert!(!p.actions().contains(&PickerAction::Accept));
        p.handle(Key::Down);
        assert_eq!(p.valid(), p.candidate_id() == Some("other"));
        assert_eq!(p.handle(Key::Esc), Flow::Stay);
        assert_eq!(p.handle(Key::Esc), Flow::Close(false));
        assert_eq!(p.result(), Some(&PickerResult::Cancelled));
        assert_eq!(p.candidate_id(), None);
    }
}

#[test]
fn filters_are_independent_and_no_match_cannot_commit_a_hidden_draft() {
    let catalog = themes();
    let mut a = theme(catalog.clone());
    let mut b = Picker::new(
        PickerSpec::new("second", "Second", "themes"),
        catalog,
        Some("solar".into()),
        None,
    );
    a.browse(Key::Char('U'));
    a.collapse();
    b.browse(Key::Char('m'));
    a.open();
    assert_eq!((a.filter(), a.candidate_id()), ("U", Some("dusk")));
    assert_eq!((b.filter(), b.candidate_id()), ("m", Some("mist")));
    assert!(a.plain_text(30, 6).contains("* Solar"));
    a.handle(Key::Char('é'));
    assert_eq!(a.message().as_deref(), Some("No matches"));
    assert_eq!(a.handle(Key::Enter), Flow::Stay);
    a.handle(Key::Backspace);
    assert_eq!(a.candidate_id(), Some("dusk"));
    a.handle(Key::Esc);
    a.handle(Key::Esc);
    assert_eq!((a.filter(), a.candidate_id()), ("", Some("solar")));
    assert_eq!(a.result(), Some(&PickerResult::Cancelled));
    b.discard();
    assert_eq!(b.result(), None);
    assert_eq!(b.candidate_id(), Some("solar"));
}

#[test]
fn no_search_or_missing_current_requires_an_explicit_move() {
    let mut p = Picker::new(
        PickerSpec {
            search: None,
            ..PickerSpec::new("a", "A", "themes")
        },
        themes(),
        None,
        None,
    );
    assert!(!p.browse(Key::Char('m')));
    assert!(!p.browse(Key::Backspace));
    assert_eq!(p.handle(Key::Enter), Flow::Stay);
    p.browse(Key::Down);
    assert_eq!(p.candidate_id(), Some("solar"));
}

// GUARD: hidden_drafts_and_offscreen_catalog_data_are_fingerprinted
#[test]
fn hidden_drafts_and_offscreen_catalog_data_are_fingerprinted() {
    let mut a = theme(themes());
    let mut b = a.clone();
    a.browse(Key::Down);
    for p in [&mut a, &mut b] {
        p.browse(Key::Char('z'));
        p.collapse();
    }
    assert_eq!(a.view(), b.view());
    assert_ne!(a.fingerprint(), b.fingerprint());
    let mut c = b.clone();
    let mut choices = themes().choices().to_vec();
    choices[2].terms.push("fog".into());
    c.refresh(PickerCatalog::new(choices).unwrap());
    assert_eq!(c.view(), b.view());
    assert_ne!(c.fingerprint(), b.fingerprint());
}

#[test]
fn grouped_menu_search_and_inspection_survive_narrow_layout() {
    let mut ruby = PickerChoice::new("rb", "Ruby");
    ruby.group = Some("Recent".into());
    let mut rust = PickerChoice::new("rs", "Rust with a long distinguishing suffix");
    rust.group = ruby.group.clone();
    rust.badge = Some(".rs".into());
    rust.terms.push("ferris".into());
    let mut p = Picker::new(
        PickerSpec::new("lang", "Language", "languages"),
        PickerCatalog::new([ruby, rust]).unwrap(),
        Some("rb".into()),
        None,
    );
    p.browse(Key::Down);
    let full = p.plain_text(64, 9);
    assert!(
        full.contains("Recent") && full.contains("* Ruby") && full.contains("[.rs]"),
        "{full}"
    );
    let small = p.plain_text(20, 6);
    assert!(
        small.contains("Language") && small.contains("›  Rust") && small.contains("Esc"),
        "{small}"
    );
    for _ in 0..32 {
        p.browse(Key::Right);
    }
    assert!(p.plain_text(20, 6).contains("suffix"));
    p.browse(Key::Left);
    for c in "Ferris".chars() {
        p.browse(Key::Char(c));
    }
    assert_eq!(p.window().total, 1);
    assert_eq!(p.candidate_id(), Some("rs"));
    for width in [0, 1, 5, 14, 30, 90] {
        for height in 0..10 {
            let output = p.output(width, height);
            output.validate(width, height).unwrap();
            #[cfg(feature = "ratatui")]
            {
                let lines = newtui::ratatui_lines(&output, |_| Default::default());
                assert_eq!(
                    lines
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n"),
                    p.plain_text(width, height)
                );
            }
        }
    }
}

#[test]
fn standalone_and_parent_use_the_same_definition_but_only_one_owner_can_apply() {
    let mut standalone = theme(themes());
    let mut child = standalone.clone();
    assert!(standalone.expanded());
    assert_eq!(standalone.current_id(), Some("solar"));
    assert_eq!(standalone.candidate_id(), Some("solar"));
    assert_eq!(standalone.handle(Key::Down), Flow::Stay);
    assert!(child.browse(Key::Down));
    assert_eq!(child.candidate_id(), Some("dusk"));
    assert_eq!(child.fingerprint(), standalone.fingerprint());
    for key in [Key::Tab, Key::BackTab, Key::Esc, Key::Enter, Key::Other] {
        assert!(!child.browse(key));
        assert_eq!(child.result(), None);
    }
    assert_eq!(standalone.handle(Key::Enter), Flow::Close(true));
    assert_eq!(
        standalone.result(),
        Some(&PickerResult::Accepted("dusk".into()))
    );
    assert_eq!(standalone.handle(Key::Enter), Flow::Stay);
    assert!(standalone.actions().is_empty());
    assert_eq!(standalone.current_id(), Some("solar"));
}

// GUARD: refresh_never_accepts_a_new_occupant_of_the_old_index
#[test]
fn refresh_never_accepts_a_new_occupant_of_the_old_index() {
    let mut p = theme(themes());
    p.handle(Key::Down);
    let dusk = PickerChoice::new("dusk", "Dusk");
    let mist = PickerChoice::new("mist", "Mist");
    p.refresh(PickerCatalog::new([mist.clone(), dusk.clone()]).unwrap());
    assert_eq!(p.candidate_id(), Some("dusk"));
    p.refresh(PickerCatalog::new([dusk.clone(), mist.clone()]).unwrap());
    assert_eq!(p.window().cursor, Some(0));
    p.refresh(PickerCatalog::new([mist.clone()]).unwrap());
    assert!(p.message().unwrap().contains("dusk"));
    assert_eq!(p.candidate_id(), None);
    assert_eq!(p.handle(Key::Enter), Flow::Stay);
    p.refresh(themes());
    p.browse(Key::Char('u'));
    assert!(
        !p.valid(),
        "reappearance and filtering do not authorize a replacement"
    );
    p.browse(Key::Down);
    assert_eq!(p.candidate_id(), Some("dusk"));
    let mut unavailable = dusk;
    unavailable.disabled = Some("offline".into());
    p.refresh(PickerCatalog::new([unavailable, mist]).unwrap());
    assert!(p.message().unwrap().contains("offline"));
    assert_eq!(p.handle(Key::Enter), Flow::Stay);
    p.browse(Key::Backspace);
    assert_eq!(p.handle(Key::Enter), Flow::Stay);
    p.browse(Key::Up);
    assert_eq!(p.candidate_id(), Some("mist"));
}

// GUARD: bounded_search_and_navigation_exhaust_the_reachable_graph
#[test]
fn bounded_search_and_navigation_exhaust_the_reachable_graph() {
    let escape = properties::escape_always_leaves_something();
    let never_apply = Named::new("Esc never applies", |obs: &Observation<'_>| match obs {
        Observation::Transition {
            key: Key::Esc,
            flow: Flow::Close(true),
            ..
        } => PropertyOutcome::Violated("Esc committed a draft".into()),
        Observation::Transition { key: Key::Esc, .. } => PropertyOutcome::Held,
        _ => PropertyOutcome::NotApplicable,
    });
    let mut keys = Key::navigation();
    keys.extend([
        Key::Char('s'),
        Key::Char('u'),
        Key::Backspace,
        Key::Tab,
        Key::BackTab,
        Key::Other,
    ]);
    for count in 0..=3 {
        for disabled in 0..(1 << count) {
            let catalog =
                PickerCatalog::new(themes().choices()[..count].iter().cloned().enumerate().map(
                    |(i, mut c)| {
                        if disabled & (1 << i) != 0 {
                            c.disabled = Some("unavailable".into());
                        }
                        c
                    },
                ))
                .unwrap();
            let report = Explorer::new(keys.clone()).explore(
                || {
                    let mut spec = PickerSpec::new("theme", "Theme", "themes");
                    spec.search = Some(2);
                    spec.viewport = 1;
                    Picker::new(spec, catalog.clone(), Some("solar".into()), None)
                },
                &[
                    &escape,
                    &never_apply,
                    &properties::selection_is_always_in_range(),
                ],
            );
            assert!(report.exhausted && report.is_clean(), "{report}");
        }
    }
}

#[test]
fn clamped_scroll_skips_disabled_choices_and_survives_collapse() {
    let catalog = PickerCatalog::new((0..200).map(|i| {
        let mut c = PickerChoice::new(i.to_string(), "same label");
        c.group = Some((i / 5).to_string());
        if i % 2 == 1 {
            c.disabled = Some("locked".into());
        }
        c
    }))
    .unwrap();
    let mut p = Picker::new(
        PickerSpec {
            viewport: 3,
            ..PickerSpec::new("a", "A", "items")
        },
        catalog,
        Some("0".into()),
        Some("10".into()),
    );
    assert_eq!(p.candidate_id(), Some("10"));
    for _ in 0..201 {
        p.browse(Key::Down);
    }
    assert_eq!(p.candidate_id(), Some("198"));
    assert!(!p.actions().contains(&PickerAction::Down));
    assert_eq!(p.window().choices.len(), 3);
    assert_eq!(p.window().cursor, Some(2));
    assert_eq!(p.window().top, 196);
    assert_eq!(p.handle(Key::Esc), Flow::Stay);
    assert!(!p.expanded());
    let collapsed = p.fingerprint();
    p.open();
    assert_eq!(p.window().top, 196);
    p.browse(Key::Up);
    p.collapse();
    assert_ne!(p.fingerprint(), collapsed);
    for _ in 0..101 {
        p.browse(Key::Up);
    }
    assert_eq!(p.candidate_id(), Some("0"));
    assert_eq!(p.window().top, 0);
    assert!(!p.actions().contains(&PickerAction::Up));
}
