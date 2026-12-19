use newtui::components::doc_tabs::DocTabs;
use newtui::doc_strip;
use newtui::{Component, Key};

fn three() -> DocTabs {
    let mut tabs = DocTabs::default();
    tabs.open("a", "Atlas");
    tabs.set_dirty("a", true);
    tabs.open("b", "Build");
    tabs.mark_stale("b");
    tabs.open("c", "Chart");
    tabs.handle(Key::Ctrl('e'));
    tabs
}

// GUARD: active_title_and_both_alerts_survive_every_width
#[test]
fn active_title_and_both_alerts_survive_every_width() {
    let mut tabs = three();
    for _ in 0..3 {
        let tab = tabs.active().unwrap().clone();
        for dirty in [false, true] {
            tabs.set_dirty(&tab.id, dirty);
            for stale in [false, true] {
                if stale {
                    tabs.mark_stale(&tab.id);
                } else {
                    tabs.clear_stale(&tab.id);
                }
                for width in 1..=200 {
                    let out = doc_strip(&tabs, width);
                    assert_eq!(out, doc_strip(&tabs, width));
                    out.validate(width, out.lines.len()).unwrap();
                    let text: String = out.lines.iter().map(|l| l.text()).collect();
                    let markers = format!(
                        "{}{}{}",
                        tab.title.chars().next().unwrap(),
                        if dirty { "*" } else { "" },
                        if stale { "!" } else { "" }
                    );
                    let needle = (1..=tab.title.len()).any(|n| {
                        text.contains(&markers.replacen(&tab.title[..1], &tab.title[..n], 1))
                    });
                    assert!(needle, "{width} {text:?} lacks {markers:?}");
                }
            }
        }
        tabs.handle(Key::Tab);
    }
    assert!(doc_strip(&tabs, 0).lines.is_empty());
    assert!(doc_strip(&DocTabs::default(), 12).lines.is_empty());
    tabs.open("x", "🐢\n");
    doc_strip(&tabs, 20).validate(20, 1).unwrap();
}

#[cfg(feature = "ratatui")]
#[test]
fn strip_snapshot_and_host_rectangle() {
    use newtui::render_doc_tabs;
    use ratatui::{backend::TestBackend, layout::Rect, style::Style, Terminal};
    let tabs = three();
    let mut terminal = Terminal::new(TestBackend::new(42, 6)).unwrap();
    for w in 0..=38 {
        for h in 0..=5 {
            let area = Rect::new(2, 1, w, h);
            let height =
                h.min(u16::try_from(doc_strip(&tabs, usize::from(w)).lines.len()).unwrap());
            terminal
                .draw(|frame| {
                    let body = render_doc_tabs(frame, area, &tabs, |_| Style::default());
                    assert_eq!(body, Rect::new(2, 1 + height, w, h - height));
                    frame.render_widget("body", body);
                })
                .unwrap();
        }
    }
    let buf = terminal.backend().buffer();
    let rows = (0..6)
        .map(|y| {
            (0..42)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            "",
            "  1:Atlas* V  2:Build! V  3:Chart E",
            "  body",
            "",
            "",
            ""
        ]
    );
}
