use newtui::components::compound_picker::{
    Catalogs, CompoundAction, CompoundPicker, CompoundResult, CompoundSpec, FieldSpec, Selections,
};
use newtui::components::dialer::{Dialer, DialerSpec};
use newtui::components::picker::{Picker, PickerCatalog, PickerChoice, PickerSpec};
use newtui::{Component, Flow, Key};
use Key::{BackTab, Char, Down, Enter, Esc, Right, Tab, Up};

fn map(pairs: &[(&str, &str)]) -> Selections {
    pairs.iter().map(|&(k, v)| (k.into(), v.into())).collect()
}

fn choices(pairs: &[(&str, &str)]) -> PickerCatalog {
    PickerCatalog::new(pairs.iter().map(|&(k, v)| PickerChoice::new(k, v))).unwrap()
}

fn pair() -> CompoundPicker {
    let fields = vec![
        PickerSpec::new("lead", "Lead", "leads").into(),
        PickerSpec::new("helper", "Sidekick", "helpers").into(),
        FieldSpec::from(DialerSpec::new("effort", "Effort", "levels"))
            .visible_when("lead", "orion"),
    ];
    let catalogs = Catalogs::from([
        (
            "leads".into(),
            choices(&[("atlas", "Atlas"), ("orion", "Orion")]),
        ),
        (
            "helpers".into(),
            choices(&[("swift", "Swift"), ("finch", "Finch"), ("wren", "Wren")]),
        ),
        (
            "levels".into(),
            choices(&[("low", "Low"), ("mid", "Medium"), ("high", "High")]),
        ),
    ]);
    CompoundPicker::new(
        CompoundSpec::new("pair", "Pair", fields),
        catalogs,
        map(&[("lead", "orion"), ("helper", "swift"), ("effort", "mid")]),
    )
    .unwrap()
}

fn edit(form: &mut CompoundPicker, keys: &[Key]) {
    for key in keys {
        assert_eq!(form.handle(*key), Flow::Stay);
        assert_eq!(form.result(), None);
    }
}

#[test]
fn pair_previews_every_step_and_only_the_root_finishes() {
    let mut f = pair();
    assert_eq!(f.active_path(), ["pair", "lead"]);
    assert!(f.picker("lead").unwrap().expanded());
    edit(&mut f, &[Tab, Down]);
    assert_eq!(f.candidate_id("helper"), Some("finch"));
    assert!(!f.picker("lead").unwrap().expanded());
    assert!(f.picker("helper").unwrap().expanded());
    edit(&mut f, &[Tab, Right]);
    let mut cancelled = f.clone();
    assert_eq!(cancelled.handle(Esc), Flow::Close(false));
    assert_eq!(cancelled.result(), Some(&CompoundResult::Cancelled));
    assert_eq!(&cancelled.draft(), cancelled.initial());
    assert_eq!(f.handle(Enter), Flow::Close(true));
    let expected = CompoundResult::Accepted(map(&[
        ("lead", "orion"),
        ("helper", "finch"),
        ("effort", "high"),
    ]));
    for k in [Esc, Enter, Tab, Down] {
        assert_eq!(f.handle(k), Flow::Stay);
        assert_eq!(f.result(), Some(&expected));
    }
    assert!(f.actions().is_empty());
    assert_eq!(f.picker("helper").unwrap().result(), None);
    assert_eq!(f.dialer("effort").unwrap().result(), None);
}

// GUARD: hidden_effort_cannot_leak_into_the_result
#[test]
fn hidden_effort_cannot_leak_into_the_result() {
    let mut f = pair();
    edit(&mut f, &[Up, BackTab]);
    assert_eq!(f.active_path(), ["pair", "helper"]);
    assert!(!f.plain_text(90, 8).contains("Effort"));
    edit(&mut f, &[Tab]);
    assert_eq!(f.active_path(), ["pair", "lead"]);
    assert_eq!(f.handle(Enter), Flow::Close(true));
    assert_eq!(
        f.result(),
        Some(&CompoundResult::Accepted(map(&[
            ("lead", "atlas"),
            ("helper", "swift")
        ])))
    );
}

#[test]
fn unchanged_picker_and_dialer_definitions_work_in_a_form() {
    let theme = PickerSpec::new("theme", "Theme", "themes");
    let density = DialerSpec::new("density", "Density", "spacing");
    let themes = choices(&[("solar", "Solar"), ("dusk", "Dusk"), ("mist", "Mist")]);
    let spacing = choices(&[
        ("compact", "Compact"),
        ("mid", "Comfortable"),
        ("wide", "Spacious"),
    ]);
    let mut menu = Picker::new(theme.clone(), themes.clone(), Some("solar".into()), None);
    let mut dial = Dialer::new(density.clone(), spacing.clone(), Some("mid".into()), None);
    let spec = CompoundSpec::new("editor", "Editor", vec![theme.into(), density.into()]);
    let mut f = CompoundPicker::new(
        spec,
        Catalogs::from([("themes".into(), themes), ("spacing".into(), spacing)]),
        map(&[("theme", "solar"), ("density", "mid")]),
    )
    .unwrap();
    menu.handle(Down);
    dial.handle(Right);
    edit(&mut f, &[Down, Tab, Right]);
    assert_eq!(f.candidate_id("theme"), menu.candidate_id());
    assert_eq!(f.candidate_id("density"), dial.candidate_id());
    assert_eq!(f.draft(), map(&[("theme", "dusk"), ("density", "wide")]));
    assert_eq!(f.handle(Enter), Flow::Close(true));
}

#[test]
fn search_and_focus_restore_independent_windows() {
    let mut f = pair();
    edit(&mut f, &[Char('a'), Tab, Char('w'), Down, BackTab]);
    assert_eq!(f.picker("lead").unwrap().filter(), "a");
    assert_eq!(f.picker("helper").unwrap().filter(), "w");
    assert_eq!(f.candidate_id("helper"), Some("wren"));
    edit(&mut f, &[Esc]);
    assert!(f.actions().contains(&CompoundAction::Cancel));
    edit(&mut f, &[Down]);
    assert!(f.picker("lead").unwrap().expanded());
    edit(&mut f, &[Tab, Esc, Char('r')]);
    assert!(f.picker("helper").unwrap().expanded());
    assert_eq!(f.picker("helper").unwrap().filter(), "wr");
    edit(&mut f, &[Esc]);
    assert_eq!(f.handle(Esc), Flow::Close(false));
    assert_eq!(f.picker("helper").unwrap().filter(), "");
}

#[test]
fn wide_and_narrow_rows_preserve_the_focused_menu_and_hints() {
    let mut f = pair();
    edit(&mut f, &[Tab, Down]);
    let wide = f.plain_text(90, 8);
    assert!(
        wide.contains("Lead Orion") && wide.contains("› Sidekick Finch") && wide.contains("Effort"),
        "{wide}"
    );
    assert!(
        wide.contains("* Swift") && wide.contains("Tab Effort") && wide.contains("Esc collapse"),
        "{wide}"
    );
    let small = f.plain_text(32, 8);
    let lines: Vec<_> = small.lines().collect();
    assert!(
        lines[0].contains("Lead Orion")
            && lines[1].contains("Sidekick Finch")
            && lines[2].contains("Effort"),
        "{small}"
    );
    assert!(
        small.contains("Esc collapse") && small.contains("Tab Effort"),
        "{small}"
    );
    for width in [0, 1, 4, 18, 32, 88] {
        for height in 0..10 {
            let out = f.output(width, height);
            out.validate(width, height).unwrap();
            #[cfg(feature = "ratatui")]
            assert_eq!(
                newtui::ratatui_lines(&out, |_| Default::default())
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n"),
                f.plain_text(width, height)
            );
        }
    }
}
