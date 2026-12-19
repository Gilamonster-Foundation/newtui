use newtui::components::accordion::{Accordion, AccordionSpec, Action, Item};
use newtui::components::fold_list::FoldRow;
use newtui::{Component, Fingerprint, Flow, Key};

fn job(id: &str, live: bool, rows: usize) -> Item {
    Item::new(id, "Job", if live { "running" } else { "done" })
        .detail("shared", rows)
        .active(live)
}

fn list(items: Vec<Item>) -> Accordion {
    Accordion::new(AccordionSpec::new(7, 3), items).unwrap()
}

fn header(a: &Accordion, id: &str) -> Option<usize> {
    a.layout()
        .iter()
        .position(|r| matches!(r,FoldRow::Header{item,..} if a.items()[*item].id==id))
}

// GUARD: failure_stays_anchored_while_other_jobs_finish
#[test]
fn failure_stays_anchored_while_other_jobs_finish() {
    let build = job("build", false, 8000);
    let failure = Item::new("test", "Integration tests", "1 failed").detail("report", 10);
    let mut a = list(vec![
        build.clone(),
        failure.clone(),
        job("package", true, 6),
    ]);
    assert_eq!(a.selected_id(), Some("package"));
    assert_eq!(a.window("package"), Some(3..6));
    for k in [Key::BackTab, Key::Enter, Key::Down, Key::Down] {
        a.handle(k);
    }
    assert_eq!(a.window("test"), Some(2..5));
    let row = header(&a, "test");
    assert!(row.is_some());
    let finished = vec![build, failure, job("package", false, 8)];
    a.refresh(finished.clone()).unwrap();
    assert_eq!(a.total_rows(), 6);
    let mut next = finished;
    next.push(job("publish", true, 22));
    a.refresh(next).unwrap();
    assert_eq!(a.selected_id(), Some("test"));
    assert_eq!(a.window("test"), Some(2..5));
    assert_eq!(header(&a, "test"), row);
    assert_eq!(a.window("publish"), Some(19..22));
    a.handle(Key::End);
    assert!(a.following());
    assert_eq!(a.selected_id(), Some("publish"));
    assert_eq!(a.window("test"), Some(2..5));
    assert!(header(&a, "publish").is_some());
    a.handle(Key::Up);
    a.refresh(vec![job("publish", true, 25)]).unwrap();
    assert_eq!(a.window("publish"), Some(18..21));
    a.handle(Key::End);
    a.refresh(vec![job("publish", true, 29)]).unwrap();
    assert_eq!(a.window("publish"), Some(26..29));
}

// GUARD: manual_choices_belong_to_occurrences
#[test]
fn manual_choices_belong_to_occurrences() {
    let mut a = list(vec![job("a", true, 20), job("b", true, 20)]);
    a.handle(Key::Left);
    a.handle(Key::BackTab);
    // Explicit Right pins even a body the live rule already opened.
    let auto = a.fingerprint();
    a.handle(Key::Right);
    assert_ne!(a.fingerprint(), auto);
    a.handle(Key::Up);
    a.refresh(vec![
        job("b", false, 32),
        job("a", true, 40),
        job("c", true, 7),
    ])
    .unwrap();
    assert_eq!(a.selected_id(), Some("a"));
    assert_eq!(a.window("a"), Some(16..19));
    assert_eq!(a.window("b"), Some(0..0));
    a.refresh(vec![
        job("a", false, 41),
        job("b", true, 34),
        job("c", false, 7),
    ])
    .unwrap();
    assert_eq!(a.window("a"), Some(16..19));
    assert_eq!(a.window("b"), Some(0..0));
    assert_eq!(a.window("c"), Some(0..0));
    let before = a.fingerprint();
    assert!(a
        .refresh(vec![job("a", false, 0), job("a", true, 1)])
        .is_err());
    assert_eq!(a.fingerprint(), before);
    assert!(Accordion::new(
        AccordionSpec::new(3, 1),
        [job("d", false, 3), job("d", false, 4)]
    )
    .is_err());
    a.refresh(vec![job("new", false, 41), job("b", true, 9)])
        .unwrap();
    assert_ne!(a.selected_id(), Some("new"));
    assert_eq!(a.window("new"), Some(0..0));
    assert_eq!(a.window("a"), None);
    a.refresh(vec![job("a", false, 22)]).unwrap();
    assert_eq!(a.window("a"), Some(0..0));
    assert_eq!(a.selected_id(), None);
    a.handle(Key::Tab);
    assert_eq!(a.selected_id(), Some("a"));
}

#[test]
fn anchor_survives_a_fold_above_and_resize() {
    let mut a = list(vec![
        job("a", true, 8),
        job("b", true, 10),
        job("c", true, 20),
        job("d", true, 25),
    ]);
    a.handle(Key::BackTab);
    a.handle(Key::Up);
    let before = header(&a, "c");
    a.refresh(vec![
        job("a", false, 8),
        job("b", true, 12),
        job("c", true, 23),
        job("d", true, 25),
    ])
    .unwrap();
    assert_eq!(before, header(&a, "c"));
    assert_eq!(a.window("c"), Some(16..19));
    a.resize(5, 2);
    assert_eq!(a.window("c"), Some(16..18));
    a.resize(0, 3);
    assert!(a.layout().is_empty());
    a.resize(9, 4);
    assert_eq!(a.window("c"), Some(16..20));
    a.handle(Key::Left);
    a.handle(Key::Right);
    assert_eq!(a.window("c"), Some(16..20));
    a.refresh([job("c", true, 5)]).unwrap();
    assert_eq!(a.window("c"), Some(1..5));
    a.refresh([job("c", true, 40)]).unwrap();
    assert_eq!(a.window("c"), Some(1..5));
}

#[test]
fn no_rows_unavailable_and_empty_are_distinct() {
    let mut a = list(vec![]);
    assert_eq!(a.click(0), Action::Ignored);
    assert!(a.layout().is_empty());
    assert_eq!(a.handle(Key::Esc), Flow::Close(false));
    a.refresh([
        Item::new("gone", "Summary", "expired"),
        job("empty", false, 0),
    ])
    .unwrap();
    assert_eq!(a.window("gone"), None);
    assert_eq!(a.window("empty"), Some(0..0));
    assert_eq!(a.layout().len(), 2);
    a.click(0);
    assert_eq!(a.selected_id(), Some("gone"));
    a.refresh([job("gone", false, usize::MAX), job("empty", false, 0)])
        .unwrap();
    assert_eq!(a.layout().len(), 2);
    a.click(0);
    assert_eq!(a.window("gone"), Some(0..3));
    assert_eq!(a.click(1), Action::Ignored);
    a.handle(Key::PageDown);
    assert_eq!(a.window("gone"), Some(3..6));
    a.handle(Key::PageUp);
    assert_eq!(a.window("gone"), Some(0..3));
    a.handle(Key::Tab);
    assert_eq!(a.selected_id(), Some("empty"));
}

#[test]
fn child_input_is_routed_until_escape_or_removal() {
    let child = Item::new("deploy", "Deploy", "2 hosts").child("hosts", 2);
    let mut parent = list(vec![child.clone()]);
    let mut inner = list(vec![job("west", false, 2), job("east", false, 2)]);
    parent.handle(Key::Right);
    parent.handle(Key::Char('i'));
    assert_eq!(parent.focused_child(), Some("deploy"));
    let Action::Child { id, key } = parent.dispatch(Key::BackTab) else {
        panic!()
    };
    assert_eq!(id, "deploy");
    inner.handle(key);
    assert_eq!(inner.selected_id(), Some("west"));
    assert_eq!(parent.handle(Key::Esc), Flow::Stay);
    assert_eq!(parent.focused_child(), None);
    assert_eq!(parent.selected_id(), Some("deploy"));
    parent.handle(Key::Char('i'));
    parent.refresh([job("deploy", false, 3)]).unwrap();
    assert_eq!(parent.focused_child(), None);
    assert_eq!(parent.handle(Key::Esc), Flow::Close(false));
}

#[test]
fn config_and_hidden_reader_state_affect_future_keys() {
    let mut spec = AccordionSpec::new(5, 2);
    spec.follow_latest = false;
    spec.expand_on_start = false;
    let mut a = Accordion::new(spec, [job("a", false, 5)]).unwrap();
    a.refresh([job("a", false, 5), job("b", true, 3)]).unwrap();
    assert_eq!(a.selected_id(), Some("a"));
    assert_eq!(a.window("b"), Some(0..0));
    a.handle(Key::Tab);
    a.handle(Key::Right);
    let mut b = a.clone();
    b.resize(6, 2);
    assert_eq!(a.view(), b.view());
    let fp: Fingerprint = a.fingerprint();
    assert_ne!(fp, b.fingerprint());
    a.handle(Key::Left);
    a.handle(Key::End);
    assert_eq!(a.window("b"), Some(0..0));
    a.handle(Key::Right);
    a.handle(Key::Down);
    assert_eq!(a.window("b"), Some(1..3));
}

#[test]
fn work_never_steals_the_keyboard_and_late_output_respects_a_close() {
    let mut a = list(vec![job("a", true, 4)]);
    a.refresh([job("a", true, 7), job("b", true, 0)]).unwrap();
    assert_eq!(a.selected_id(), Some("a"));
    assert!(a.following());
    a.handle(Key::Tab);
    a.handle(Key::Left);
    a.refresh([job("a", true, 8), job("b", true, 9)]).unwrap();
    assert_eq!(a.window("a"), Some(5..8));
    assert_eq!(a.window("b"), Some(0..0));
    a.handle(Key::Right);
    assert_eq!(a.window("b"), Some(6..9));
    a.handle(Key::PageUp);
    a.handle(Key::Tab);
    a.refresh([job("b", true, 20), job("a", true, 9)]).unwrap();
    assert_eq!(a.selected_id(), Some("b"));
    assert_eq!(a.window("b"), Some(3..6));
    a.handle(Key::End);
    assert_eq!(a.selected_id(), Some("a"));
    assert_eq!(a.window("b"), Some(3..6));
}

#[test]
fn completion_policy_can_keep_automatic_windows_or_fold_pinned_ones() {
    use newtui::components::accordion::OnFinish;
    for policy in [OnFinish::Keep, OnFinish::FoldAutomatic, OnFinish::FoldAll] {
        let spec = AccordionSpec {
            on_finish: policy,
            ..AccordionSpec::new(6, 2)
        };
        let mut a = Accordion::new(spec, [job("auto", true, 6), job("pin", true, 6)]).unwrap();
        a.handle(Key::Right);
        a.refresh([job("auto", false, 7), job("pin", false, 7)])
            .unwrap();
        assert_eq!(
            a.reading("auto").unwrap().expanded,
            policy == OnFinish::Keep
        );
        assert_eq!(
            a.reading("pin").unwrap().expanded,
            policy != OnFinish::FoldAll
        );
    }
}
