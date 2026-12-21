//! Show the active text range on the bottom border, clear of the resize grip.
use super::{rect, Dialog, Frame, Line, Rect, Reply, Stylize, SOFT};
use newtui::interface::dialog::{Projection, Window};

fn footer(plan: &Projection) -> Option<Rect> {
    let r = rect(plan.area);
    (r.height >= 3 && r.width >= 8).then(|| {
        let end = plan.grip.map_or(r.right() - 1, |g| g.x);
        Rect::new(r.x + 1, r.bottom() - 1, end - r.x - 1, 1)
    })
}

fn range(w: Window, room: u16) -> String {
    let height = usize::from(w.area.height);
    let width = usize::from(w.area.width);
    let lines = format!(
        "Lines {}–{} / {}",
        w.row + 1,
        w.row + height,
        w.last_row + height
    );
    if w.last_column > 0 {
        let cols = format!(
            "Cols {}–{} / {}",
            w.column + 1,
            w.column + width,
            w.last_column + width
        );
        let full = format!(" {lines}  ·  {cols} ");
        if Line::from(full.as_str()).width() <= usize::from(room) {
            full
        } else if room >= 16 {
            cols
        } else {
            format!("{} / {}", w.column + 1, w.last_column + 1)
        }
    } else if w.last_row > 0 {
        format!(" {lines}  ·  drag thumb ")
    } else {
        String::new()
    }
}

pub(super) fn draw(f: &mut Frame<'_>, d: &Dialog<Reply>) {
    let plan = d.view().unwrap();
    let Some(row) = footer(plan) else {
        return;
    };
    let w = plan.blocks[d.active_block()];
    let msg = if w.area.height == 0 {
        " Resize to see content ".into()
    } else if !d.focused() {
        " F6  return to dialog ".into()
    } else if w.last_column > 0 || w.last_row > 0 {
        range(w, row.width)
    } else if plan.grip.is_some() {
        " Drag ◢ to resize ".into()
    } else {
        return;
    };
    f.render_widget(Line::from(msg).fg(SOFT).centered(), row);
}
