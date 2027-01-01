use std::process::Command;

#[test]
fn help_and_registry_are_available_without_a_terminal() {
    let help = Command::new(env!("CARGO_BIN_EXE_newtui-catalog"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("F1 returns to catalog"));
    assert!(help.contains("--item editor"));
    assert!(help.lines().all(|line| !line.ends_with('\\')));
    let list = Command::new(env!("CARGO_BIN_EXE_newtui-catalog"))
        .arg("--list")
        .output()
        .unwrap();
    assert!(list.status.success());
    let listed = String::from_utf8(list.stdout).unwrap();
    let ids: Vec<_> = listed.lines().collect();
    assert_eq!(
        ids,
        [
            "settings_panel",
            "sparkline",
            "butterfly",
            "butterfly_history",
            "heat_meter",
            "gauge",
            "bar",
            "core_grid",
            "machine_card",
            "checklist",
            "diff",
            "bsp",
            "modal",
            "frame",
            "linked_panes",
            "fold_list",
            "picker",
            "dialer",
            "compound_picker",
            "doc_tabs",
            "accordion",
            "live_session",
            "deployment",
            "editor"
        ]
    );
}

#[test]
fn live_layouts_are_validated_before_opening_a_terminal() {
    for name in ["live_session", "deployment", "editor"] {
        let output = Command::new(env!("CARGO_BIN_EXE_newtui-catalog"))
            .args(["--item", name, "--help"])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8(output.stdout).unwrap().contains(name));
    }
    let missing = Command::new(env!("CARGO_BIN_EXE_newtui-catalog"))
        .args(["--layout", "missing-layout.yaml"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
    assert!(String::from_utf8(missing.stderr)
        .unwrap()
        .contains("missing-layout.yaml"));
}

#[test]
fn unknown_item_is_an_explicit_error_not_a_default_screenshot() {
    let output = Command::new(env!("CARGO_BIN_EXE_newtui-catalog"))
        .args(["--item", "does-not-exist"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("unknown item `does-not-exist`"));
}
