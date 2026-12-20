//! #70. Markdown is inert until the catalog explicitly opts in.
use super::*;

#[test]
fn one_marked_block_does_not_arm_the_rest_of_the_runbook() {
    let layout = include_str!("../../../../demos/layouts/session.yaml");
    let doc=format!("# Restore\n\n~~~mermaid\nflowchart LR\nBad --> ignored\n~~~\n\n> ~~~newtui\n> nope\n> ~~~\n\n~~~~text\n~~~newtui\nexample\n~~~\n~~~~\n\n~~~newtui\n{layout}~~~\n\nKeep this prose.");
    let mut page = newtui_markdown::MarkdownDoc::new(&doc);
    assert!(page.rendered().to_string().contains("Keep this prose"));
    assert_eq!(page.source(), doc);
    assert_eq!(Definition::runbook(&doc).unwrap(), Definition::session());
    let err = Definition::runbook(&doc.replace("source: draft", "source: unknown")).unwrap_err();
    assert!(
        err.contains("children[3].source") && err.contains("line "),
        "{err}"
    );
    assert!(Definition::runbook(&doc.replace("~~~newtui", "~~~yaml")).is_err());
}

const SESSION: &str = include_str!("../../../../demos/runbooks/session.md");
const PARTS: &str = include_str!("../../../../demos/runbooks/session-sections.md");
const GRAPH: &str = include_str!("../../../../demos/runbooks/session-diagram.md");

fn rejects(text: &str, line: usize, fragment: &str) {
    let e = Definition::runbook(text).unwrap_err();
    assert!(
        e.starts_with(&format!("line {line} ")) && e.contains(fragment),
        "wanted {line}, {fragment} in {e}"
    );
}

#[test]
fn bad_edges_point_at_original_lines() {
    let edge = "session --> history[\"History\"]";
    for (bad, line, why) in [
        ("banner --> session", 9, "cycle"),
        ("session --> banner", 9, "ambiguous order"),
        ("plan --> banner", 9, "multiple parents"),
        ("session --> missing", 9, "undeclared"),
        ("click history callback", 9, "one parent"),
        ("session --> history --> plan", 9, "one parent"),
        ("session --> history[\"<b>HTML</b>\"]", 9, "one parent"),
        ("banner --> history", 9, "only frame"),
        ("", 7, "missing edge"),
    ] {
        rejects(&GRAPH.replace(edge, bad), line, why);
    }
    rejects(
        &GRAPH.replace("flowchart TB", "graph LR"),
        7,
        "flowchart TB",
    );
    rejects(
        &GRAPH.replace("source: events", "source: missing"),
        21,
        "children[2].source",
    );
    rejects(&GRAPH.replace("%% newtui", "%% ordinary"), 18, "pair one");
    rejects(&GRAPH.replace("newtui-map session", "yaml"), 5, "no marked");
    rejects(
        &GRAPH.replace("newtui-map session", "newtui-map bad-id"),
        18,
        "unsupported",
    );
}

#[test]
fn prose_and_examples_cannot_introduce_another_layout() {
    rejects(
        "~~~mermaid\nflowchart TB\n frame --> editor\n~~~",
        1,
        "no marked",
    );
    rejects("~~~newtui\nversion: 1\nroot: {}", 1, "unclosed");
    rejects("~~~newtui-part session\nid: banner\n~~~", 1, "heading");
    rejects(
        "## One\n~~~newtui-part session\nid: banner\n~~~\n~~~newtui-part session\nid: plan\n~~~",
        5,
        "per heading",
    );
    rejects("## A\n~~~newtui-part session\n~~~", 2, "empty");
    rejects(
        "~~~newtui\nversion: 1\n~~~\n~~~newtui\nversion: 1\n~~~",
        4,
        "one layout",
    );
    rejects(
        &SESSION.replace("source: events", "source: other"),
        15,
        "children[1].source",
    );
    rejects(
        &SESSION.replace("preview_rows: 3", "execute: forbidden"),
        17,
        "execute",
    );
    rejects(
        &SESSION.replace("preview_rows: 3", "source: another"),
        17,
        "duplicate",
    );
    let index = PARTS.lines().position(|s| s == "source: events").unwrap() + 1;
    rejects(
        &PARTS.replace("source: events", "source: unreadable"),
        index,
        "children[1].source",
    );
    assert_eq!(
        Definition::runbook(&SESSION.replace('\n', "\r\n")).unwrap(),
        Definition::session()
    );
}

#[test]
fn remove_the_plan_in_prose_without_a_host_change() {
    let without = SESSION
        .lines()
        .filter(|s| !s.contains("slot: above_input"))
        .collect::<Vec<_>>()
        .join("\n");
    for (doc, has_plan) in [(SESSION, true), (without.as_str(), false)] {
        let mut demo = Demo::new(Definition::runbook(doc).unwrap(), Theme::Dark);
        demo.advance(story::READY);
        demo.current.editor.insert("use this instruction");
        press(&mut demo, KeyCode::Enter);
        let frame = screen(&mut demo, 80, 24);
        assert_eq!(demo.current.frame().plan > 0, has_plan, "{frame}");
        assert_eq!(demo.current.plan().is_some(), has_plan);
        assert!(frame.contains("use this instruction"));
    }
}

#[test]
fn plain_reader_and_explicit_loader_show_the_same_runbook() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../demos/runbooks/session.md");
    let cli = crate::options::Options::parse(["--runbook", path].map(str::to_owned)).unwrap();
    let mut page = newtui_markdown::MarkdownDoc::new(SESSION);
    let mut demo = Demo::new(cli.live.unwrap(), Theme::Dark).with_ascii(true);
    demo.advance(story::READY - 1);
    let terminal = screen(&mut demo, 62, 15)
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    let plain = page
        .rendered()
        .to_string()
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(page.source(), SESSION);
    assert!(plain.contains("above_input") && plain.contains("ordinary example"));
    assert!(terminal.contains("Starting session"));
    let views = format!("## Plain Markdown\n\n~~~text\n{}\n~~~\n\n## Terminal at 62 × 15\n\n~~~text\n{terminal}\n~~~\n",plain.trim());
    assert_eq!(include_str!("../../../../demos/runbooks/views.md"), views);
}
