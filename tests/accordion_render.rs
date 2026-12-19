use newtui::components::accordion::{Accordion, AccordionSpec, Item};
use newtui::{Component, Key, Run, Tone, WidgetLine};

fn fixture() -> Accordion {
    Accordion::new(
        AccordionSpec::new(6, 2),
        [
            Item::new("build", "Compile", "✓ 12s").detail("out", 1200),
            Item::new("test", "Tests", "✗ 1 failed").detail("out", 3),
            Item::new("log", "Report", "expired"),
        ],
    )
    .unwrap()
}

fn line(item: &Item, n: usize, _: usize) -> WidgetLine {
    assert_eq!(item.id, "test", "never request collapsed or missing rows");
    WidgetLine::new(vec![Run::new(format!("line {n}"), Tone::Plain)])
}

#[test]
fn one_row_summaries_and_widths() {
    let mut a = fixture();
    a.handle(Key::BackTab);
    a.handle(Key::Right);
    a.handle(Key::Down);
    for width in 0..=120 {
        let output = a.output(width, |_| Tone::Label, line);
        output.validate(width, 6).unwrap();
        assert_eq!(output, a.output(width, |_| Tone::Label, line));
        let text = output
            .lines
            .iter()
            .map(WidgetLine::text)
            .collect::<Vec<_>>();
        if width >= 32 {
            assert!(
                text[0].contains("Compile")
                    && text[0].contains("1200")
                    && text[0].ends_with("✓ 12s")
            );
            assert!(text[1].contains("Tests") && text[1].ends_with("✗ 1 failed"));
            assert!(text[2].contains("line 1") && text[3].contains("line 2"));
            assert!(text[4].contains("Report") && text[4].ends_with("expired"));
        }
        if width >= 4 {
            assert!(text[0].contains('C') && text[4].contains('R'));
        }
    }
}

#[cfg(feature = "ratatui")]
#[test]
fn ratatui_clips_to_the_assigned_rectangle() {
    use ratatui::{backend::TestBackend, layout::Rect, style::Style, Terminal};
    let mut a = fixture();
    a.click(1);
    let mut t = Terminal::new(TestBackend::new(44, 10)).unwrap();
    for (w, h) in [(36, 6), (10, 3), (1, 1), (0, 0), (12, 5)] {
        let area = Rect::new(2, 2, w, h);
        t.draw(|f| a.draw(f, area, |_| Tone::Healthy, line, |_| Style::default()))
            .unwrap();
        let buf = t.backend().buffer();
        let expected = a.output(w.into(), |_| Tone::Healthy, line);
        for y in 0..10 {
            let row = (0..44).map(|x| buf[(x, y)].symbol()).collect::<String>();
            let mut want = " ".repeat(44);
            if y >= 2 && y < h + 2 {
                want.replace_range(
                    2..2 + usize::from(w),
                    &expected.lines[usize::from(y - 2)].text(),
                );
            }
            assert_eq!(row, want);
        }
    }
}
