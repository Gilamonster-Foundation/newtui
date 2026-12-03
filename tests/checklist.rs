use newtui::{
    checklist, checklist_height, ChecklistStep, StepState, Tone, WidgetNoticeKind, WidgetOutput,
};

/// A plan mid-flight: one step done, one active with a long command, a
/// failure with its reason, and a word no row can hold.
fn plan() -> Vec<ChecklistStep<'static>> {
    vec![
        ChecklistStep::new(
            StepState::Done,
            "Read help.rs and slash_registry.rs; confirm both help pages exist",
        ),
        ChecklistStep::new(
            StepState::Active,
            "Roll up /dgx in help_lines(): replace the 8 '/dgx <sub>' lines with one rollup line",
        )
        .detail(
            "verify",
            "grep -c '/dgx status\\|/dgx models\\|/dgx ps' newt-tui/src/help.rs",
        ),
        ChecklistStep::new(StepState::Failed, "Update the golden corpus")
            .detail("verify", "cargo test -p newt-eval golden")
            .detail(
                "result",
                "stopped: tests/golden/help-surface.golden differs",
            ),
        ChecklistStep::new(
            StepState::Todo,
            "Regenerate docs/a-deliberately-unbroken-path-segment-that-is-longer-than-a-row.md",
        ),
        ChecklistStep::new(StepState::Todo, "Open the pull request"),
    ]
}

fn body_text(output: &WidgetOutput) -> String {
    output.lines[1..]
        .iter()
        .flat_map(|line| line.text().chars().collect::<Vec<_>>())
        .filter(|glyph| *glyph != ' ')
        .collect()
}

/// Everything the body owes the reader, in order, with the spaces removed.
fn owed(steps: &[ChecklistStep<'_>], numbered: bool) -> String {
    let mut text = String::new();
    for (index, step) in steps.iter().enumerate() {
        text.push(match step.state {
            StepState::Active => '\u{2192}',
            StepState::Done => '\u{2713}',
            StepState::Failed => '\u{2717}',
            _ => '\u{b7}',
        });
        if numbered {
            text.push_str(&format!("{}.", index + 1));
        }
        text.push_str(step.text);
        for detail in &step.details {
            text.push_str(detail.label);
            text.push_str(detail.text);
        }
    }
    text.replace(' ', "")
}

fn fallback(output: &WidgetOutput) -> Option<&'static str> {
    output.notices.iter().find_map(|notice| match notice.kind {
        WidgetNoticeKind::LayoutFallback { rendered, .. } => Some(rendered),
        _ => None,
    })
}

#[test]
fn a_checklist_fills_its_rectangle_at_every_size() {
    let steps = plan();
    for subset in [&steps[..0], &steps[..1], &steps[..]] {
        for width in 0..=40 {
            for height in 0..=24 {
                checklist("plan", subset, width, height)
                    .validate(width, height)
                    .unwrap_or_else(|error| panic!("{width}x{height}: {error}"));
            }
        }
    }
}

// GUARD: wrapping_keeps_every_character_in_order — this is a guard; tests/mutations.rs must show it red.
#[test]
fn wrapping_keeps_every_character_in_order() {
    let steps = plan();
    // Ten columns is the narrowest that still holds the longest label here.
    for width in 10..=96 {
        let height = checklist_height(&steps, width);
        let output = checklist("plan", &steps, width, height);
        output.validate(width, height).unwrap();
        assert_eq!(
            body_text(&output),
            owed(&steps, fallback(&output).is_none()),
            "width {width} lost or reordered text"
        );
        assert!(
            output.lines.last().unwrap().text().trim() != "",
            "width {width}: the reported height has a spare row"
        );
    }
    assert!(
        fallback(&checklist("plan", &steps, 96, 1)).is_none(),
        "the sweep must reach the numbered layout"
    );
}

#[test]
fn a_step_wraps_under_its_own_text() {
    let steps = plan();
    let output = checklist("plan", &steps, 40, checklist_height(&steps, 40));
    let rows: Vec<String> = output.lines.iter().map(|line| line.text()).collect();
    assert_eq!(
        rows[1].trim_end(),
        "\u{2713} 1. Read help.rs and slash_registry.rs;"
    );
    assert_eq!(rows[2].trim_end(), "     confirm both help pages exist");
    assert_eq!(
        rows[3].trim_end(),
        "\u{2192} 2. Roll up /dgx in help_lines():"
    );
    let verify = rows
        .iter()
        .position(|row| row.contains("verify"))
        .expect("the active step shows its command");
    assert!(rows[verify].starts_with("     verify grep -c"));
    assert!(
        rows[verify + 1].starts_with("       "),
        "a command's continuation hangs under it: {:?}",
        rows[verify + 1]
    );
}

// GUARD: a_short_viewport_keeps_the_header_and_the_active_step — this is a guard; tests/mutations.rs must show it red.
#[test]
fn a_short_viewport_keeps_the_header_and_the_active_step() {
    let mut steps: Vec<_> = (0..9)
        .map(|_| ChecklistStep::new(StepState::Done, "an earlier step"))
        .collect();
    steps.push(ChecklistStep::new(StepState::Active, "the step in hand"));
    steps.push(ChecklistStep::new(StepState::Todo, "a later step"));
    let full = checklist_height(&steps, 40);
    assert_eq!(full, 12);

    for height in 2..full {
        let output = checklist("plan", &steps, 40, height);
        output.validate(40, height).unwrap();
        assert!(output.lines[0].text().starts_with("plan"), "{height}");
        assert!(
            output
                .lines
                .iter()
                .any(|line| line.text().contains("the step in hand")),
            "height {height} scrolled the active step away"
        );
        let Some(WidgetNoticeKind::OmittedRows { before, after }) =
            output.notices.iter().map(|notice| &notice.kind).next()
        else {
            panic!("height {height} hides rows without saying so");
        };
        assert_eq!(before + after + height, full, "height {height}");
    }
    assert!(checklist("plan", &steps, 40, full).notices.is_empty());
}

#[test]
fn one_row_is_a_progress_summary() {
    let steps = plan();
    let output = checklist("plan", &steps, 40, 1);
    assert_eq!(
        output.lines[0].text().trim_end(),
        "plan  \u{2588}\u{2592}\u{2717}\u{b7}\u{b7}  1/5"
    );
    let strip: Vec<Tone> = output.lines[0].runs[2..7]
        .iter()
        .map(|run| run.tone)
        .collect();
    assert_eq!(
        strip,
        [
            Tone::Healthy,
            Tone::Accent,
            Tone::Critical,
            Tone::Muted,
            Tone::Muted
        ]
    );

    // The count outlasts the strip, and the strip outlasts the title.
    assert_eq!(
        checklist("plan", &steps, 10, 1).lines[0].text(),
        "\u{2588}\u{2592}\u{2717}\u{b7}\u{b7}  1/5"
    );
    assert_eq!(checklist("plan", &steps, 5, 1).lines[0].text(), "1/5  ");
    assert_eq!(checklist("plan", &steps, 2, 1).lines[0].text(), "1/");

    let done = [ChecklistStep::new(StepState::Done, "only")];
    let count = checklist("", &done, 12, 1).lines[0].runs[2].clone();
    assert_eq!((count.text.as_str(), count.tone), ("1/1", Tone::Healthy));
}

// GUARD: a_checklist_too_narrow_for_text_says_so — this is a guard; tests/mutations.rs must show it red.
#[test]
fn a_checklist_too_narrow_for_text_says_so() {
    let steps = plan();
    assert_eq!(fallback(&checklist("plan", &steps, 21, 9)), None);
    assert_eq!(fallback(&checklist("plan", &steps, 20, 9)), Some("compact"));
    assert_eq!(fallback(&checklist("plan", &steps, 3, 9)), Some("compact"));

    let marks = checklist("plan", &steps, 2, 6);
    assert_eq!(fallback(&marks), Some("marks"));
    let column: String = marks.lines[1..]
        .iter()
        .map(|line| line.text().chars().next().unwrap())
        .collect();
    assert_eq!(
        column, "\u{2713}\u{2192}\u{2717}\u{b7}\u{b7}",
        "one row and one mark per step"
    );
}

#[test]
fn tones_separate_the_step_in_hand_from_the_rest() {
    let steps = plan();
    let output = checklist("plan", &steps, 96, checklist_height(&steps, 96));
    let tones = |needle: &str| -> Vec<Tone> {
        output
            .lines
            .iter()
            .find(|line| line.text().contains(needle))
            .unwrap_or_else(|| panic!("no row shows {needle:?}"))
            .runs
            .iter()
            .filter(|run| run.text.trim() != "")
            .map(|run| run.tone)
            .collect()
    };
    assert_eq!(
        tones("Read help.rs"),
        [Tone::Healthy, Tone::Muted, Tone::Muted]
    );
    assert_eq!(
        tones("Roll up /dgx"),
        [Tone::Accent, Tone::Muted, Tone::Accent]
    );
    assert_eq!(tones("grep -c"), [Tone::Label, Tone::Muted]);
    assert_eq!(tones("stopped:"), [Tone::Label, Tone::Caution]);
    assert_eq!(
        tones("Open the pull"),
        [Tone::Muted, Tone::Muted, Tone::Plain]
    );
}

#[test]
fn host_text_outside_the_alphabet_is_replaced_and_counted() {
    let steps = [
        // CJK and an emoji take two columns each, so they stay outside the
        // alphabet however far its single-column table reaches.
        ChecklistStep::new(StepState::Active, "\u{65e5}\u{672c} done\nand more")
            .detail("verify", "echo \u{1f98e}"),
    ];
    // A newline flows as a space in wrapped text; a tab in a title cannot.
    let output = checklist("the\tplan", &steps, 40, 3);
    assert!(output.lines[0].text().starts_with("the?plan"));
    output.validate(40, 3).unwrap();
    assert_eq!(
        output.lines[1].text().trim_end(),
        "\u{2192} 1. ?? done and more"
    );
    assert!(output.notices.iter().any(|notice| matches!(
        notice.kind,
        WidgetNoticeKind::GlyphReplacements { count: 4 }
    )));
}

#[test]
fn no_steps_is_a_header_and_an_empty_notice() {
    let output = checklist("plan", &[], 20, 3);
    output.validate(20, 3).unwrap();
    assert_eq!(output.lines[0].text().trim_end(), "plan  0/0");
    assert_eq!(output.notices[0].message(), "No data");
    assert_eq!(checklist_height(&[], 20), 1);
}
