use super::{paragraph, Action, Command, Dialog, Host, Placement, Reply, Runtime};
use newtui::{
    components::fold_list::FoldRow,
    interface::{dialog::Format, scrollbar::Part},
    layout::Rect as Area,
};
use ratatui::{
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Clear},
    Frame,
};

mod footer;

const INK: Color = Color::Rgb(13, 21, 32);
const BAR: Color = Color::Rgb(22, 36, 51);
const PANEL: Color = Color::Rgb(26, 42, 59);
const LITERAL: Color = Color::Rgb(15, 28, 42);
const MINT: Color = Color::Rgb(105, 230, 198);
const SKY: Color = Color::Rgb(130, 196, 255);
const SOFT: Color = Color::Rgb(146, 168, 192);
const FAINT: Color = Color::Rgb(85, 110, 138);
const TEXT: Color = Color::Rgb(226, 237, 247);
const GOLD: Color = Color::Rgb(255, 200, 110);

pub(super) fn area(r: Rect) -> Area {
    Area {
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
    }
}
fn rect(a: Area) -> Rect {
    Rect::new(a.x, a.y, a.width, a.height)
}
fn row(r: Rect, n: u16) -> Rect {
    Rect::new(r.x, r.y.saturating_add(n), r.width, u16::from(n < r.height))
}
fn fill(f: &mut Frame<'_>, r: Rect, bg: Color) {
    f.render_widget(Block::default().bg(bg), r);
}
fn center(r: Rect, w: u16, h: u16) -> Rect {
    let (w, h) = (w.min(r.width), h.min(r.height));
    Rect::new(r.x + (r.width - w) / 2, r.y + (r.height - h) / 2, w, h)
}

pub(super) fn draft_area(rt: &Runtime) -> Rect {
    let Some(p) = rt.region("input") else {
        return Rect::default();
    };
    let r = rect(p.region.area);
    Rect::new(r.x + 3, r.y, r.width.saturating_sub(4), r.height.min(1))
}

type Live<'a, 'b> = (&'a Dialog<'b, Reply>, &'a [Text<'static>]);

fn tools(host: &Host, rt: &Runtime) -> impl Iterator<Item = (Action, Rect, Line<'static>)> {
    let spec = host.spec();
    let label = if spec.placement == Placement::Screen {
        "Overlay"
    } else {
        "Inline"
    };
    let mode = if spec.modal { "Modal" } else { "Non-modal" };
    let wrap = if spec
        .blocks
        .iter()
        .any(|b| b.format == Format::Preformatted && b.wrap)
    {
        "Wrap on"
    } else {
        "Wrap off"
    };
    let header = rt
        .region("banner")
        .map(|p| rect(p.region.area))
        .unwrap_or_default();
    let r = row(header, 1);
    let mut x = r.x;
    [
        ("F2", label, Action::Place),
        ("F3", mode, Action::Mode),
        ("F4", wrap, Action::Wrap),
        ("F5", "Reopen", Action::Open),
        ("F6", "Focus", Action::Focus),
        ("F7", "Style", Action::Style),
        ("F8", "Center", Action::Center),
        ("^C", "Quit", Action::Quit),
    ]
    .into_iter()
    .map(move |(key, value, a)| {
        let line = Line::from(vec![
            Span::styled(format!("  {key} "), Style::default().fg(SKY).bold()),
            value.fg(SOFT),
        ]);
        let width = u16::try_from(line.width()).unwrap_or_default();
        let area = Rect::new(x, r.y, width, r.height).intersection(r);
        x = x.saturating_add(width);
        (a, area, line)
    })
}

pub(super) fn toolbar_hit(host: &Host, rt: &Runtime, x: u16, y: u16) -> Option<Action> {
    tools(host, rt)
        .find(|(_, area, _)| area.contains((x, y).into()))
        .map(|(a, _, _)| a)
}

pub(super) fn page(f: &mut Frame<'_>, host: &mut Host, rt: &Runtime, live: Option<Live<'_, '_>>) {
    let screen = f.area();
    fill(f, screen, INK);
    let muted = live.is_some_and(|(d, _)| d.focused() && d.spec().modal);
    let accent = if muted { FAINT } else { MINT };
    let mut title = vec![
        "  NEWT AGENT  ".bold().fg(INK).bg(MINT),
        "  /  ".fg(FAINT),
        "Runbook review".bold().fg(TEXT),
    ];
    if screen.width >= 58 {
        title.push("    LOCAL DEMO".fg(SOFT));
    }
    f.render_widget(Line::from(title).bg(BAR), row(screen, 0));
    for (_, area, line) in tools(host, rt) {
        f.render_widget(line, area);
    }
    if let (Some(place), Some(list)) = (rt.region("activity"), rt.list("activity")) {
        let region = rect(place.region.area);
        for (index, line) in list.layout().iter().enumerate() {
            let r = row(region, u16::try_from(index).unwrap_or(u16::MAX));
            match line {
                FoldRow::Header { item, .. } => {
                    let item = &list.items()[*item];
                    let marker = if list.reading(&item.id).is_some_and(|s| s.expanded) {
                        "  ▾  "
                    } else {
                        "  ▸  "
                    };
                    f.render_widget(
                        Line::from(vec![
                            marker.fg(accent),
                            item.summary.as_str().fg(if muted { SOFT } else { TEXT }),
                            format!("    {}", item.status).fg(accent),
                        ]),
                        r,
                    );
                }
                FoldRow::Body { line, .. } => {
                    let note = match line {
                        0 => "    ops/rollback.md     ·     1 file     ·     18 lines",
                        2 => "    Compare the canary against the target before rollout.",
                        4 => "    West       2.40%    ▲   exceeds threshold",
                        5 => "    East       0.08%    ✓   within threshold",
                        7 => "    Awaiting the operator’s review",
                        _ => "",
                    };
                    f.render_widget(Line::from(vec!["  │".fg(FAINT), note.fg(FAINT)]), r);
                }
                _ => {}
            }
        }
    }
    if let Some(p) = rt.region("input") {
        let r = rect(p.region.area);
        let editing = live.is_some_and(|(d, _)| !d.focused() && rt.focused() == Some("input"));
        let normal = Style::default()
            .fg(if editing { TEXT } else { SOFT })
            .bg(BAR);
        fill(f, row(r, 0), BAR);
        f.render_widget(
            " › ".bold().fg(if editing { MINT } else { FAINT }),
            row(r, 0),
        );
        host.draft.set_style(normal);
        host.draft.set_cursor_style(if editing {
            Style::default().fg(INK).bg(MINT)
        } else {
            normal
        });
        f.render_widget(&host.draft, draft_area(rt));
        let hint = if live.is_none() {
            " Enter  reopen      F2  placement      F3  modality      q  quit".into()
        } else if editing {
            " Editing local draft     F6  back to the dialog".into()
        } else {
            format!(
                " {} select   {} confirm   {} close   ↑↓ scroll   {} block   ^C quit",
                host.keys.hint(Command::Next),
                host.keys.hint(Command::Accept),
                host.keys.hint(Command::Close),
                host.keys.hint(Command::NextBlock)
            )
        };
        f.render_widget(Line::from(hint).fg(SOFT), row(r, 1));
    }
    if let Some((d, texts)) = live {
        prompt(f, d, texts);
    } else {
        receipt(f, host, rt);
    }
}

fn prompt(f: &mut Frame<'_>, d: &Dialog<Reply>, texts: &[Text<'static>]) {
    let plan = d.view().unwrap();
    let surface = rect(plan.area);
    if surface.is_empty() {
        return;
    }
    let accent = if d.focused() { MINT } else { FAINT };
    f.render_widget(Clear, surface);
    let mut title = format!(" {} ", d.spec().title);
    if surface.width >= 34 {
        title.push_str(if d.spec().modal {
            " ·  modal "
        } else {
            " ·  non-modal "
        });
    }
    if plan.title_bar.is_some() && surface.width >= 52 {
        title.push_str("  ⠿  drag to move ");
    }
    let panel = Block::bordered()
        .border_type(BorderType::Rounded)
        .bg(PANEL)
        .border_style(Style::default().fg(accent))
        .title(title.bold().fg(accent));
    f.render_widget(panel, surface);
    if let Some(close) = plan.close {
        f.render_widget(" × ".bold().fg(INK).bg(accent), rect(close));
    }
    for (i, w) in plan.blocks.iter().enumerate() {
        let r = rect(w.area);
        if r.is_empty() {
            continue;
        }
        let b = &d.spec().blocks[i];
        let literal = b.format == Format::Preformatted;
        let background = if literal { LITERAL } else { PANEL };
        fill(f, r, background);
        let scroll = |n| u16::try_from(n).unwrap_or(u16::MAX);
        let content = paragraph(&texts[i], b.wrap)
            .scroll((scroll(w.row), scroll(w.column)))
            .style(
                Style::default()
                    .bg(background)
                    .fg(if literal { SKY } else { TEXT }),
            );
        let inset = if !literal && r.width > 4 { 1 } else { 0 };
        f.render_widget(
            content,
            Rect::new(r.x + inset, r.y, r.width - inset * 2, r.height),
        );
        let focus = i == d.active_block() && d.focused();
        for y in r.y..r.bottom() {
            let mark = if focus { "┃" } else { "│" };
            f.render_widget(
                mark.fg(if focus { GOLD } else { FAINT }),
                Rect::new(surface.x, y, 1, 1),
            );
        }
        for bar in plan.scrollbars(i) {
            let gutter = rect(bar.area());
            for cell in gutter.positions() {
                let part = bar.hit(cell.x, cell.y).expect("painted cell");
                let color = match part {
                    Part::Thumb if focus => GOLD,
                    Part::Thumb => TEXT,
                    Part::Track => FAINT,
                    Part::Backward | Part::Forward => accent,
                };
                f.render_widget(
                    bar.symbols.glyph(part).to_string().fg(color).bg(INK),
                    Rect::new(cell.x, cell.y, 1, 1),
                );
            }
        }
    }
    for b in &plan.buttons {
        let name = &d.spec().responses[b.index].label;
        let r = rect(b.area);
        let active = d.selected() == Some(b.index);
        let (fg, bg) = if active { (INK, accent) } else { (TEXT, BAR) };
        fill(f, r, bg);
        let label = if active && r.width >= 12 {
            format!("› {name} ‹")
        } else {
            name.clone()
        };
        f.render_widget(Line::from(label).centered().bold().fg(fg), r);
    }
    footer::draw(f, d);
    if let Some(r) = plan.grip {
        f.render_widget(" ◢".bold().fg(GOLD), rect(r));
    }
}

const AGAIN: [(Action, &str); 3] = [
    (Action::Open, "Reopen"),
    (Action::Place, "Switch area"),
    (Action::Mode, "Switch mode"),
];

fn receipt_box(rt: &Runtime) -> Rect {
    center(rect(rt.viewport()), 66, 9)
}

fn receipt_buttons(rt: &Runtime) -> impl Iterator<Item = (Action, &'static str, Rect)> {
    let r = receipt_box(rt);
    let count = if r.width >= 42 { 3 } else { 1 };
    let width = r.width.saturating_sub(2) / count;
    AGAIN
        .into_iter()
        .take(usize::from(count))
        .filter(move |_| r.height >= 5 && r.width >= 4)
        .enumerate()
        .map(move |(i, (a, label))| {
            (
                a,
                label,
                Rect::new(
                    r.x + 1 + width * (i as u16),
                    r.bottom().saturating_sub(2),
                    width,
                    1,
                ),
            )
        })
}

pub(super) fn receipt_hit(host: &Host, rt: &Runtime, x: u16, y: u16) -> Option<Action> {
    if !receipt_box(rt).contains((x, y).into()) {
        return toolbar_hit(host, rt, x, y);
    }
    receipt_buttons(rt)
        .find(|(_, _, a)| a.contains((x, y).into()))
        .map(|(a, _, _)| a)
}

fn receipt(f: &mut Frame<'_>, h: &Host, rt: &Runtime) {
    let r = receipt_box(rt);
    f.render_widget(Clear, r);
    f.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Newt Agent  /  Host result ")
            .fg(MINT)
            .bg(PANEL),
        r,
    );
    if r.height < 5 || r.width < 4 {
        return;
    }
    f.render_widget(
        Line::from(h.outcome.as_deref().unwrap_or_default())
            .bold()
            .fg(GOLD)
            .centered(),
        row(r, 2),
    );
    if r.height >= 7 {
        f.render_widget(
            Line::from("Simulation complete. No files changed.")
                .fg(TEXT)
                .centered(),
            row(r, 4),
        );
    }
    for (a, label, area) in receipt_buttons(rt) {
        let (bg, fg) = if a == Action::Open {
            (MINT, INK)
        } else {
            (BAR, TEXT)
        };
        fill(f, area, bg);
        f.render_widget(Line::from(label).fg(fg).bold().centered(), area);
    }
}
