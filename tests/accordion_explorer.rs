use newtui::components::accordion::{Accordion, AccordionSpec, Item};
use newtui::components::fold_list::FoldRow;
use newtui::{properties, Component, Explorer, Fingerprint, Flow, Key, View};

fn fixture(reverse: bool) -> Vec<Item> {
    let mut items = vec![
        Item::new("a", "same", "ok")
            .detail("shared", 2)
            .active(!reverse),
        Item::new("b", "same", "ok")
            .detail("shared", 2)
            .active(reverse),
    ];
    if reverse {
        items.reverse();
    }
    items
}

// Drive the same snapshot refresh the host uses on an extra bounded input.
struct Walk(Accordion, usize);
impl Component for Walk {
    fn fingerprint(&self) -> Fingerprint {
        self.0.fingerprint()
    }
    fn view(&self) -> View {
        self.0.view()
    }
    fn handle(&mut self, key: Key) -> Flow {
        let a = &mut self.0;
        let before = a.clone();
        let flow = if key == Key::Char('r') {
            a.refresh(fixture(a.items()[0].id == "a")).unwrap();
            assert_eq!(a.selected_id(), before.selected_id());
            Flow::Stay
        } else {
            a.handle(key)
        };
        let layout = a.layout();
        assert!(layout.len() <= self.1);
        assert!(a.top() <= a.total_rows().saturating_sub(self.1));
        for row in layout {
            match row {
                FoldRow::Header { item, selected, .. } => assert_eq!(
                    selected,
                    a.selected_id() == Some(a.items()[item].id.as_str())
                ),
                FoldRow::Body { item, line, .. } => {
                    assert!(a.window(&a.items()[item].id).unwrap().contains(&line))
                }
                FoldRow::Hint { .. } => panic!("collapsed frames have one row"),
            }
        }
        for item in a.items() {
            let id = &item.id;
            let r = a.reading(id).unwrap();
            let prior = before.reading(id).unwrap();
            let expected = if before.selected_id() == Some(id.as_str()) {
                match key {
                    Key::Right => Some(true),
                    Key::Left => Some(false),
                    Key::Enter | Key::Char(' ') => Some(!prior.expanded),
                    _ => prior.manual,
                }
            } else {
                prior.manual
            };
            assert_eq!(r.manual, expected);
            // Finishing a job also preserves an open reader who scrolled
            // away from the tail. A restart still follows the live policy.
            let was_live = before
                .items()
                .iter()
                .find(|it| it.id == *id)
                .unwrap()
                .active;
            let automatic = item.active || (prior.expanded && (!was_live || !prior.tail));
            assert_eq!(r.expanded, expected.unwrap_or(automatic));
            let range = a.window(id).unwrap();
            assert!(range.end <= 2 && range.len() <= 1);
            if !r.expanded {
                assert!(range.is_empty());
            }
        }
        flow
    }
}

// GUARD: small_live_accordions_exhaust_their_graphs
#[test]
fn small_live_accordions_exhaust_their_graphs() {
    for h in [0, 1, 3] {
        let report = Explorer::new([
            Key::Tab,
            Key::BackTab,
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::PageUp,
            Key::PageDown,
            Key::Enter,
            Key::Char(' '),
            Key::Char('r'),
            Key::End,
            Key::Other,
            Key::Esc,
        ])
        .explore(
            || {
                Walk(
                    Accordion::new(AccordionSpec::new(h, 1), fixture(false)).unwrap(),
                    h,
                )
            },
            &[
                &properties::escape_always_closes_without_applying(),
                &properties::selection_is_always_in_range(),
            ],
        );
        assert!(report.exhausted && report.is_clean(), "{report}");
    }
}
