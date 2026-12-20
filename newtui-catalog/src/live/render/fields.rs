//! A form widget embedded beside the scene or taking the available width.
use super::{Paint, Shortcuts, Target, Targets, S};
use crate::live::fields::{label, Fields};
use newtui::Key;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    widgets::{Block, Widget},
};

pub(super) struct Form<'a> {
    pub fields: &'a mut Fields,
    pub keys: &'a Shortcuts,
    pub paint: Paint,
    pub targets: &'a mut Targets,
}

impl Widget for Form<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let p = self.paint;
        let w = area.width;
        let h = area.height;
        let x = area.x;
        let y = area.y;
        let fields = self.fields;
        let back = self.keys.label(S::Fields);
        let mode = self.keys.label(S::Mode);
        let next = self.keys.label(S::Edit(Key::Tab));
        let prev = self.keys.label(S::Edit(Key::BackTab));
        let submit = self.keys.label(S::Edit(Key::Enter));
        Block::default().bg(p.base).fg(p.body).render(area, buf);
        let row = |buf: &mut Buffer, i: u16, text: &str, style: Style| {
            if i < h {
                buf.set_stringn(x, y + i, text, usize::from(w), style);
            }
        };
        let title = Style::default().fg(p.accent).bg(p.panel).bold();
        if h >= 5 {
            Block::default()
                .bg(p.panel)
                .render(Rect::new(x, y, w, 1), buf);
            let title_text = format!("  Deployment draft    {back} back");
            let nav = format!("  {next} next    {prev} previous");
            row(buf, 0, &title_text, title);
            row(buf, 1, &nav, Style::default().fg(p.muted));
            self.targets
                .shortcuts(Rect::new(x, y, w, 1), &title_text, &[("back", S::Fields)]);
            self.targets.shortcuts(
                Rect::new(x, y + 1, w, 1),
                &nav,
                &[
                    ("next", S::Edit(Key::Tab)),
                    ("previous", S::Edit(Key::BackTab)),
                ],
            );
        }
        let roomy = h >= 21;
        let single = h < 12;
        let mut top = if h < 5 {
            0
        } else if roomy {
            4
        } else {
            2
        };
        let bottom = if h < 5 { h } else { h - 2 };
        for (i, (name, field)) in ["Environment", "Rollout label", "Operator note"]
            .into_iter()
            .zip(&mut fields.inputs)
            .enumerate()
        {
            let focused = fields.selected == i && !fields.blurred;
            if single && fields.selected != i {
                continue;
            }
            let mark = if focused { p.symbol("›", ">") } else { " " };
            if h > 1 {
                let header = format!(" {mark} {name}   {}", label(field));
                let style = Style::default().fg(if focused { p.hot } else { p.muted });
                row(buf, top, &header, style.bold());
                self.targets.add(
                    Rect::new(x, y + top, w, 1).intersection(area),
                    Target::Label(i),
                );
                top += 1;
            }
            let height = if single || i == 2 {
                bottom.saturating_sub(top).clamp(1, 6)
            } else {
                1
            };
            let pad = if w > 6 { 3 } else { 0 };
            let region = Rect::new(x, y + top, w, height);
            let bg = if focused { p.focus } else { p.panel };
            Block::default().bg(bg).render(region, buf);
            let style = Style::default().bg(bg).fg(p.body);
            field.set_style(style);
            field.set_cursor_style(if focused {
                style.bg(p.accent).fg(p.base)
            } else {
                style
            });
            let inner = Rect::new(x + pad, y + top, w - pad * 2, height);
            self.targets
                .add(region.intersection(area), Target::Field(i, inner));
            (&*field).render(inner, buf);
            top += height + u16::from(roomy);
        }
        if h >= 5 {
            let tip = fields
                .notice
                .as_deref()
                .and_then(|s| s.lines().next())
                .unwrap_or("Edit locally. Each field keeps its mode.");
            let info = Style::default().fg(p.muted);
            row(buf, h - 2, &format!("  {tip}"), info);
            let hints = format!("  {mode} mode    {submit} check    {back} back");
            row(buf, h - 1, &hints, info.fg(p.hot));
            self.targets.shortcuts(
                Rect::new(x, y + h - 1, w, 1),
                &hints,
                &[
                    ("mode", S::Mode),
                    ("check", S::Edit(Key::Enter)),
                    ("back", S::Fields),
                ],
            );
        }
    }
}
