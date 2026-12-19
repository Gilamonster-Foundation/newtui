use newtui::components::compound_picker::{
    Catalogs, CompoundAction, CompoundPicker, CompoundResult, CompoundSpec, FieldSpec, Selections,
};
use newtui::components::dialer::DialerSpec;
use newtui::components::picker::{PickerCatalog, PickerChoice, PickerSpec};
use newtui::{Component, Flow, Key};
use Key::{BackTab, Char, Down, Enter, Esc, Right, Tab, Up};

fn catalog(ids: &[&str]) -> PickerCatalog {
    PickerCatalog::new(ids.iter().map(|&id| PickerChoice::new(id, id))).unwrap()
}

fn menu(id: &str, src: &str) -> FieldSpec {
    PickerSpec::new(id, id, src).into()
}

fn group(id: &str, fields: Vec<FieldSpec>) -> FieldSpec {
    CompoundSpec::new(id, id, fields).into()
}

fn pairs(rows: &[(&str, &str)]) -> Selections {
    rows.iter().map(|&(k, v)| (k.into(), v.into())).collect()
}

fn zones() -> CompoundPicker {
    let spec = CompoundSpec::new(
        "site",
        "Site",
        vec![
            menu("region", "regions"),
            menu("zone", "").source_by(
                "region",
                pairs(&[("east", "east_zones"), ("west", "west_zones")]),
            ),
            group(
                "advanced",
                vec![
                    DialerSpec::new("size", "Size", "sizes").into(),
                    group("options", vec![menu("extra", "sizes")]),
                ],
            )
            .visible_when("region", "west"),
            menu("tail", "sizes"),
        ],
    );
    CompoundPicker::new(
        spec,
        Catalogs::from([
            ("regions".into(), catalog(&["east", "west"])),
            ("east_zones".into(), catalog(&["e1", "e2"])),
            ("west_zones".into(), catalog(&["w1", "w2"])),
            ("sizes".into(), catalog(&["small", "large"])),
        ]),
        pairs(&[
            ("region", "east"),
            ("zone", "e2"),
            ("size", "small"),
            ("extra", "small"),
            ("tail", "large"),
        ]),
    )
    .unwrap()
}

fn edit(f: &mut CompoundPicker, keys: &[Key]) {
    for &key in keys {
        assert_eq!(f.handle(key), Flow::Stay);
        assert!(f.result().is_none());
    }
}

// GUARD: changed_region_requires_deliberate_zone_reselection
#[test]
fn changed_region_requires_deliberate_zone_reselection() {
    let mut f = zones();
    assert!(!f.active("size"));
    edit(&mut f, &[Down]);
    assert_eq!(f.problem().unwrap().field, "zone");
    assert!(f.actions().contains(&CompoundAction::ShowError));
    edit(&mut f, &[Enter, Enter]);
    assert_eq!(f.active_path(), ["site", "zone"]);
    assert_eq!(f.picker("zone").unwrap().window().cursor, None);
    assert!(!f.draft().contains_key("zone"));
    assert!(f.plain_text(90, 9).contains("Choose again"));
    edit(&mut f, &[Char('w'), Enter]);
    assert!(!f.valid());
    edit(&mut f, &[Down, Tab, Enter, Right]);
    assert_eq!(f.active_path(), ["site", "advanced", "size"]);
    assert!(f.plain_text(110, 8).contains("region west"));
    assert!(f.actions().contains(&CompoundAction::LeaveGroup));
    edit(&mut f, &[Esc]);
    assert_eq!(f.active_path(), ["site", "advanced"]);
    assert_eq!(f.candidate_id("size"), Some("large"));
    edit(&mut f, &[Tab]);
    assert_eq!(f.active_path(), ["site", "tail"]);
    assert_eq!(f.handle(Enter), Flow::Close(true));
    assert_eq!(
        f.result(),
        Some(&CompoundResult::Accepted(pairs(&[
            ("region", "west"),
            ("zone", "w1"),
            ("size", "large"),
            ("extra", "small"),
            ("tail", "large")
        ])))
    );
}

#[test]
fn nested_escape_peels_one_level_and_tab_continues_in_parent() {
    let mut f = zones();
    edit(&mut f, &[Down, Tab, Down, Tab, Enter, Tab, Enter, Down]);
    assert_eq!(f.active_path(), ["site", "advanced", "options", "extra"]);
    let mut tab = f.clone();
    assert!(tab.view().footer.contains("Tab tail"));
    edit(&mut tab, &[Tab]);
    assert_eq!(tab.active_path(), ["site", "tail"]);
    edit(&mut f, &[Esc]);
    assert!(f.view().footer.contains("Esc back"));
    edit(&mut f, &[Esc]);
    assert_eq!(f.active_path(), ["site", "advanced", "options"]);
    edit(&mut f, &[Esc]);
    assert_eq!(f.active_path(), ["site", "advanced"]);
    assert_eq!(f.candidate_id("extra"), Some("large"));
    assert_eq!(f.handle(Esc), Flow::Close(false));
    assert_eq!(f.result(), Some(&CompoundResult::Cancelled));
    assert_eq!(
        f.draft(),
        pairs(&[("region", "east"), ("zone", "e2"), ("tail", "large")])
    );
}

#[test]
fn external_refresh_repairs_focus_and_never_selects_a_replacement() {
    let mut f = zones();
    edit(&mut f, &[Down, Tab, Down, Tab, Enter]);
    f.refresh("regions", catalog(&["east"])).unwrap();
    assert_eq!(f.active_path(), ["site", "tail"]);
    assert!(!f.active("advanced") && !f.active("size"));
    assert!(!f.valid());
    edit(&mut f, &[Enter, Down, Tab, Char('e'), Down]);
    assert_eq!(f.candidate_id("zone"), Some("e1"));
    f.refresh("east_zones", catalog(&["e2", "e1"])).unwrap();
    let zone = f.picker("zone").unwrap();
    assert_eq!(zone.filter(), "e");
    assert_eq!(zone.window().cursor, Some(1));
    let disabled = PickerChoice {
        disabled: Some("closed".into()),
        ..PickerChoice::new("e1", "e1")
    };
    f.refresh(
        "east_zones",
        PickerCatalog::new([disabled, PickerChoice::new("e2", "e2")]).unwrap(),
    )
    .unwrap();
    assert!(f.problem().unwrap().reason.contains("closed"));
    edit(&mut f, &[Enter]);
    f.refresh("east_zones", catalog(&["e1", "e2"])).unwrap();
    assert!(!f.valid());
    assert!(!f.problem().unwrap().reason.contains("closed"));
    edit(&mut f, &[Up]);
    assert!(f.valid());
    let before = f.fingerprint();
    assert!(f.refresh("unknown", catalog(&[])).is_err());
    assert_eq!(before, f.fingerprint());
}

#[test]
fn forward_dependencies_use_only_active_drivers() {
    let spec = CompoundSpec::new(
        "r",
        "Root",
        vec![
            menu("effect", "m").visible_when("child", "on"),
            group("gate", vec![menu("child", "m")]).enabled_when("switch", "on"),
            menu("switch", "m"),
        ],
    );
    let mut f = CompoundPicker::new(
        spec,
        Catalogs::from([("m".into(), catalog(&["off", "on"]))]),
        pairs(&[("child", "on"), ("switch", "off"), ("effect", "off")]),
    )
    .unwrap();
    assert_eq!(f.draft(), pairs(&[("switch", "off")]));
    edit(&mut f, &[Down, Tab]);
    assert_eq!(f.active_path(), ["r", "effect"]);
    edit(&mut f, &[BackTab, Up]);
    assert_eq!(f.draft(), pairs(&[("switch", "off")]));
    assert!(!f.plain_text(80, 6).contains("effect"));
}

#[test]
fn duplicate_ids_unknown_references_and_cycles_are_rejected_before_use() {
    let catalogs = Catalogs::from([("m".into(), catalog(&["x"]))]);
    for (id, fields) in [
        ("x", vec![menu("x", "m"), group("g", vec![menu("x", "m")])]),
        ("r", vec![menu("r", "m")]),
        ("x", vec![menu("x", "missing")]),
        ("x", vec![menu("x", "m").enabled_when("missing", "a")]),
        ("x", vec![menu("x", "m").visible_when("x", "x")]),
        (
            "x",
            vec![
                menu("x", "m").source_by("y", pairs(&[("x", "missing")])),
                menu("y", "m"),
            ],
        ),
        (
            "x",
            vec![
                menu("x", "m").source_by("y", pairs(&[("x", "m")])),
                menu("y", "m").visible_when("x", "x"),
            ],
        ),
        (
            "g",
            vec![group("g", vec![menu("x", "m")]).visible_when("x", "x")],
        ),
        ("g", vec![group("g", vec![]).source_by("x", pairs(&[]))]),
        (
            "x",
            vec![group("g", vec![]), menu("x", "m").visible_when("g", "x")],
        ),
    ] {
        let e = CompoundPicker::new(
            CompoundSpec::new("r", "R", fields),
            catalogs.clone(),
            Selections::new(),
        )
        .unwrap_err();
        assert_eq!(e.field, id);
        assert!(e.to_string().contains(id));
    }
    let err = CompoundPicker::new(
        CompoundSpec::new("r", "R", vec![]),
        catalogs,
        pairs(&[("ghost", "x")]),
    )
    .unwrap_err();
    assert_eq!(err.field, "ghost");
}

#[test]
fn empty_and_disabled_inputs_block_apply_and_still_cancel() {
    for fields in [
        vec![],
        vec![group("empty", vec![])],
        vec![menu("a", "empty")],
        vec![DialerSpec::new("d", "D", "blocked").into()],
    ] {
        let disabled = PickerChoice {
            disabled: Some("locked".into()),
            ..PickerChoice::new("id", "label")
        };
        let mut f = CompoundPicker::new(
            CompoundSpec::new("r", "R", fields),
            Catalogs::from([
                ("empty".into(), catalog(&[])),
                ("blocked".into(), PickerCatalog::new([disabled]).unwrap()),
            ]),
            Selections::new(),
        )
        .unwrap();
        assert!(!f.valid());
        assert!(f.problem().is_some());
        edit(&mut f, &[Enter, Down, Right, Tab, Enter]);
        assert!(f.draft().is_empty());
        assert!(!f.plain_text(40, 6).trim().is_empty());
        if f.actions().contains(&CompoundAction::Collapse) {
            edit(&mut f, &[Esc]);
        }
        assert_eq!(f.handle(Esc), Flow::Close(false));
    }
}

#[test]
fn source_case_and_condition_references_must_name_known_choices() {
    let catalogs = Catalogs::from([("items".into(), catalog(&["real"]))]);
    for field in [
        menu("target", "items").visible_when("driver", "typo"),
        menu("target", "items").source_by("driver", pairs(&[("typo", "items")])),
    ] {
        let spec = CompoundSpec::new("r", "R", vec![field, menu("driver", "items")]);
        let error = CompoundPicker::new(spec, catalogs.clone(), Selections::new()).unwrap_err();
        assert_eq!(error.field, "target");
        assert!(error.reason.contains("typo"));
    }
}
