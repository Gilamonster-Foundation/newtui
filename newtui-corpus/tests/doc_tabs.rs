use newtui::{components::doc_tabs::DocTabs, properties};
use newtui_corpus::{
    check, export,
    model::{Artifact, Domain, Input, Verdict},
};
use serde_json::{json, Value};

fn open(seed: &Value) -> Result<DocTabs, String> {
    if seed != &json!("unsaved") {
        return Err("unknown seed".into());
    }
    let mut tabs = DocTabs::default();
    tabs.open("ops", "Runbook");
    tabs.set_dirty("ops", true);
    tabs.take_events();
    Ok(tabs)
}

fn state(tabs: &DocTabs) -> Value {
    json!({"pending":tabs.confirming(),"open":tabs.active().is_some()})
}

#[test]
fn portable_confirm_trace_distinguishes_discard_from_decline() {
    let claim = properties::escape_always_leaves_something();
    let artifact = export(
        "newtui.doc-tabs/v1",
        json!("unsaved"),
        Domain {
            alphabet: vec![Input::Ctrl('w'), Input::Esc, Input::Other, Input::Enter],
            max_depth: 8,
            max_states: 16,
        },
        || open(&json!("unsaved")).unwrap(),
        &[&claim],
        state,
    )
    .unwrap();
    assert!(artifact.corpus.exploration.exhausted);
    assert_eq!(artifact.corpus.exploration.verdict, Verdict::Clean);
    let loaded = Artifact::from_json(&artifact.to_json().unwrap()).unwrap();
    for key in [Input::Enter, Input::Esc, Input::Other] {
        assert!(loaded.corpus.events.iter().any(|event|matches!(event.trace.steps.as_slice(),
            [request,answer] if request.key==Input::Ctrl('w') && request.after.intent["pending"]==true &&
                answer.key==key && answer.after.intent==json!({"pending":false,"open":key!=Input::Enter}))));
    }
    assert_eq!(
        check(&loaded, open, &[&claim], state).unwrap(),
        loaded.corpus.events.len()
    );
}
