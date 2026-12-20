//! Display the frame's measured regions before entering the live tour.
use super::Scenario;
use newtui::interface::{Pin, Slot};
use newtui::layout::{
    frame::{Anchor, Editor, Frame},
    Rect,
};
use newtui::{Run, Tone, WidgetLine, WidgetOutput};

pub fn output(scenario: Scenario, width: usize, height: u16) -> WidgetOutput {
    let area = Rect {
        width: u16::try_from(width).unwrap_or(u16::MAX),
        height,
        ..Rect::default()
    };
    let p = Frame {
        banner: 3,
        pin: if scenario == Scenario::Long {
            Pin::Scroll
        } else {
            Pin::OnReach
        },
        body: Some(if scenario == Scenario::Empty { 0 } else { 42 }),
        accessory: usize::from(scenario != Scenario::Empty),
        editor: Some(Editor {
            rows: 1,
            max_rows: 3,
            cursor: 0,
        }),
    }
    .project(area, Anchor::Tail);
    let lines = (0..height)
        .map(|y| {
            let (label, tone) = match p.hit(0, y) {
                Some((Slot::Header, _)) => ("Session ready".to_owned(), Tone::Accent),
                Some((Slot::Body, i)) => (format!("  Event {}", i + 1), Tone::Plain),
                Some((Slot::AboveInput, _)) => ("Plan    1/3".to_owned(), Tone::Label),
                Some((Slot::Footer, _)) => ("> Write a prompt".to_owned(), Tone::Accent),
                None => (String::new(), Tone::Plain),
            };
            WidgetLine::new(vec![Run::new(format!("{label:<width$.width$}"), tone)])
        })
        .collect();
    WidgetOutput::new(lines)
}
