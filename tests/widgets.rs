use newtui::{
    bar, butterfly, core_grid, gauge, heat_meter, sparkline, CoreSeries, Run, SparkDirection, Tone,
    WidgetLine, WidgetOutput,
};

#[test]
fn shared_glyph_projection_and_content_notices_obey_the_widget_contract() {
    use newtui::{
        declared_glyph_or_replacement, NoticeVisibility, WidgetContentState, WidgetNotice,
        WidgetNoticeKind,
    };
    let text: String = "A 日本語\n·░▒█"
        .chars()
        .map(declared_glyph_or_replacement)
        .collect();
    WidgetOutput::new(vec![WidgetLine::new(vec![Run::new(&text, Tone::Plain)])])
        .validate(text.chars().count(), 1)
        .unwrap();
    assert_eq!(text, "A ????·░▒█");
    for state in [
        WidgetContentState::Empty,
        WidgetContentState::InvalidInput,
        WidgetContentState::Unsupported,
        WidgetContentState::ResourceLimited,
        WidgetContentState::Cancelled,
        WidgetContentState::Failed,
    ] {
        let notice = WidgetNotice {
            kind: WidgetNoticeKind::ContentState { state },
            visibility: NoticeVisibility::Hidden,
        };
        let message = notice.message();
        assert!(!message.is_empty());
        WidgetOutput::new(vec![WidgetLine::new(vec![Run::new(
            &message,
            Tone::Caution,
        )])])
        .validate(message.len(), 1)
        .unwrap();
    }
}

#[test]
fn widget_output_is_styled_text_without_component_semantics() {
    let output = WidgetOutput::new(vec![WidgetLine::new(vec![
        Run::new("cpu ", Tone::Label),
        Run::new("\u{2588}\u{2592}\u{2591}", Tone::Healthy),
    ])]);

    assert_eq!(output.lines[0].runs[0].text, "cpu ");
    assert_eq!(output.lines[0].runs[1].tone, Tone::Healthy);

    let meter = butterfly(25.0, 75.0, 100.0, "TX", "RX", 16, 1);
    assert!(meter.lines[0]
        .runs
        .iter()
        .any(|run| run.text == "|" && run.tone == Tone::Accent));
}

fn domains() -> Vec<Vec<f64>> {
    vec![
        vec![],
        vec![4.0],
        vec![4.0, 4.0, 4.0],
        vec![0.0, 0.0, 0.0],
        vec![0.0, 100.0, 0.0],
        vec![200.0],
        vec![-10.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![f64::NEG_INFINITY],
    ]
}

fn rectangles() -> [(usize, usize); 5] {
    [(0, 0), (0, 1), (1, 0), (1, 1), (8, 3)]
}

fn assert_shape(output: &WidgetOutput, width: usize, height: usize) {
    output.validate(width, height).unwrap_or_else(|error| {
        panic!("{width}x{height} output violated its rectangle: {error}: {output:?}")
    });
}

// GUARD: every_widget_survives_the_full_numeric_domain_and_degenerate_rectangles — this is a guard; tests/mutations.rs must show it red.
#[test]
fn every_widget_survives_the_full_numeric_domain_and_degenerate_rectangles() {
    for values in domains() {
        for (width, height) in rectangles() {
            assert_shape(
                &sparkline(&values, 100.0, width, height, SparkDirection::Up),
                width,
                height,
            );
            assert_shape(
                &sparkline(&values, 100.0, width, height, SparkDirection::Down),
                width,
                height,
            );

            let value = values.first().copied().unwrap_or(0.0);
            assert_shape(
                &butterfly(value, value, 100.0, "TX", "RX", width, height),
                width,
                height,
            );
            assert_shape(
                &heat_meter("label", value, "100%", width, height),
                width,
                height,
            );
            assert_shape(&gauge("daily", value, 100.0, width, height), width, height);
            assert_shape(
                &bar("cpu", value, 100.0, "100%", width, height),
                width,
                height,
            );

            let core = CoreSeries {
                label: "c0",
                current: value,
                history: &values,
                maximum: 100.0,
            };
            assert_shape(&core_grid(&[core], width, height), width, height);
        }
    }
}

#[test]
fn invalid_maxima_are_empty_signal_not_panics() {
    for maximum in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_shape(&sparkline(&[50.0], maximum, 8, 2, SparkDirection::Up), 8, 2);
        assert_shape(&butterfly(50.0, 50.0, maximum, "", "", 8, 1), 8, 1);
        assert_shape(&gauge("g", 50.0, maximum, 8, 1), 8, 1);
        assert_shape(&bar("b", 50.0, maximum, "x", 8, 1), 8, 1);
        assert_shape(
            &core_grid(
                &[CoreSeries {
                    label: "0",
                    current: 50.0,
                    history: &[50.0],
                    maximum,
                }],
                8,
                1,
            ),
            8,
            1,
        );
    }
}

#[test]
fn narrow_widgets_clip_labels_instead_of_panicking() {
    for output in [
        heat_meter("a label wider than its home", 50.0, "also wide", 3, 1),
        gauge("a label wider than its home", 50.0, 100.0, 3, 1),
        bar(
            "a label wider than its home",
            50.0,
            100.0,
            "also wide",
            3,
            1,
        ),
        butterfly(50.0, 50.0, 100.0, "left is wide", "right is wide", 3, 1),
    ] {
        assert_shape(&output, 3, 1);
    }
}

// GUARD: gauge_fill_is_monotone_in_value — this is a guard; tests/mutations.rs must show it red.
#[test]
fn gauge_fill_is_monotone_in_value() {
    let width = 4;
    let mut previous = 0;

    // Four columns are shorter than every caption in this sweep, so this measures the bar rather
    // than accidentally proving that a widening caption contains no block glyphs.
    for value in (0..=100).step_by(5) {
        let output = gauge("daily", f64::from(value), 100.0, width, 1);
        assert_shape(&output, width, 1);
        let filled = output.lines[0]
            .text()
            .chars()
            .filter(|glyph| *glyph == '\u{2588}')
            .count();
        assert!(
            filled >= previous,
            "gauge fill decreased from {previous} to {filled} at value {value}"
        );
        previous = filled;
    }

    // The endpoints keep a fixed-but-monotone rendering from satisfying the ordering law.
    assert_eq!(
        gauge("daily", 0.0, 100.0, width, 1).lines[0]
            .text()
            .chars()
            .filter(|glyph| *glyph == '\u{2588}')
            .count(),
        0
    );
    assert_eq!(previous, width);
}

// GUARD: sparkline_preserves_sample_order_and_right_alignment — this is a guard; tests/mutations.rs must show it red.
#[test]
fn sparkline_preserves_sample_order_and_right_alignment() {
    let retained_tail = sparkline(
        &[100.0, 0.0, 0.0, 0.0, 0.0, 100.0, 0.0],
        100.0,
        4,
        1,
        SparkDirection::Up,
    );
    assert_shape(&retained_tail, 4, 1);
    assert_eq!(retained_tail.lines[0].text(), "  \u{2588} ");

    let short_series = sparkline(&[0.0, 100.0], 100.0, 4, 1, SparkDirection::Up);
    assert_shape(&short_series, 4, 1);
    assert_eq!(short_series.lines[0].text(), "   \u{2588}");
}

// GUARD: undeclared_label_glyphs_are_visibly_replaced — this is a guard; tests/mutations.rs must show it red.
#[test]
fn undeclared_label_glyphs_are_visibly_replaced() {
    for output in [
        // CJK, an emoji, a combining mark, a tab and a fullwidth letter: two
        // columns or none, so none of them can be counted as one.
        gauge("\u{65e5}\u{672c}", 5.0, 10.0, 20, 1),
        bar("\u{65e5}\u{672c}", 5.0, 10.0, "\u{1f680}s", 20, 1),
        heat_meter("cafe\u{301}", 50.0, "\t3", 20, 1),
        butterfly(5.0, 5.0, 10.0, "\u{65e5}\u{672c}", "\u{ff21}rx", 20, 1),
    ] {
        let text = output.lines[0].text();
        assert!(
            text.contains('?'),
            "an undeclared label glyph vanished without a visible replacement: {text:?}"
        );
        assert_shape(&output, 20, 1);
    }
}

#[cfg(feature = "ratatui")]
#[test]
fn ratatui_conversion_asks_the_host_for_every_style() {
    use ratatui::backend::{Backend, CrosstermBackend};
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::style::{Color, Style};
    use ratatui::widgets::{Paragraph, Widget};
    use std::cell::Cell;

    let output = WidgetOutput::new(vec![WidgetLine::new(vec![
        Run::new("ok", Tone::Healthy),
        Run::new("!", Tone::Critical),
    ])]);
    let calls = Cell::new(0);
    let lines = newtui::ratatui_lines(&output, |tone| {
        calls.set(calls.get() + 1);
        Style::default().fg(if tone == Tone::Healthy {
            Color::Green
        } else {
            Color::Red
        })
    });
    assert_eq!(calls.get(), 2);
    assert_eq!(lines[0].spans.len(), 2);

    let area = Rect::new(0, 0, 3, 1);
    let mut buffer = Buffer::empty(area);
    Paragraph::new(lines).render(area, &mut buffer);
    assert_eq!(buffer[(0, 0)].symbol(), "o");
    assert_eq!(buffer[(1, 0)].symbol(), "k");
    assert_eq!(buffer[(2, 0)].symbol(), "!");
    assert_eq!(buffer[(0, 0)].fg, Color::Green);
    assert_eq!(buffer[(2, 0)].fg, Color::Red);

    // Exercise the real backend without opening a terminal or querying its size.
    let mut bytes = Vec::new();
    let mut backend = CrosstermBackend::new(&mut bytes);
    backend
        .draw((0..3).map(|column| (column, 0, &buffer[(column, 0)])))
        .unwrap();
    Backend::flush(&mut backend).unwrap();
    let terminal_text = String::from_utf8(bytes).unwrap();
    assert!(terminal_text.contains("ok"));
    assert!(terminal_text.contains('!'));
    assert!(terminal_text.contains("\u{1b}["));
}
