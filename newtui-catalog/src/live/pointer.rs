//! Record the visible rectangles while painting, including compact layouts.
//! Pointer actions use the same logical shortcuts as the keyboard.
use super::{Demo, Response, S};
use ratatui::{
    crossterm::event::{MouseButton, MouseEvent, MouseEventKind as Kind},
    layout::Rect,
};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
pub(super) enum Target {
    Action(S),
    Label(usize),
    Field(usize, Rect),
}

#[derive(Default)]
pub(super) struct Targets {
    pub scene: Rect,
    items: Vec<(Rect, Target)>,
}

impl Targets {
    pub fn add(&mut self, rect: Rect, target: Target) {
        self.items.push((rect, target));
    }

    // Include the shortcut immediately before its label, even if remapped.
    pub fn shortcuts(&mut self, area: Rect, line: &str, actions: &[(&str, S)]) {
        for &(name, action) in actions {
            let Some((prefix, _)) = line.split_once(&format!(" {name}")) else {
                continue;
            };
            let key = prefix.split_whitespace().next_back().unwrap_or_default();
            let left = prefix.width() - key.width();
            let width = key.width() + 1 + name.width();
            if left < area.width as usize {
                let rect = Rect::new(area.x + left as u16, area.y, width as u16, 1);
                self.add(rect.intersection(area), Target::Action(action));
            }
        }
    }
}

impl Demo {
    pub(crate) fn mouse(&mut self, event: MouseEvent) -> Response {
        let (x, y) = (event.column, event.row);
        let pos = (x, y).into();
        let scene = self.targets.scene;
        if event.kind == Kind::Down(MouseButton::Left) {
            if let Some(&(_, target)) = self
                .targets
                .items
                .iter()
                .rev()
                .find(|(r, _)| r.contains(pos))
            {
                match target {
                    Target::Action(action) => {
                        if !scene.contains(pos) && self.fields.open {
                            self.fields.blurred = false;
                        }
                        return self.action(action);
                    }
                    Target::Field(index, _) | Target::Label(index) => {
                        self.fields.selected = index;
                        self.fields.blurred = false;
                        self.fields.notice = None;
                        if let Target::Field(_, inner) = target {
                            self.fields.inputs[index].click(inner, x, y);
                        }
                    }
                }
                return Response::Stay;
            }
        }
        if scene.contains(pos)
            && !self.guide
            && self
                .current
                .pointer(x - scene.x, y - scene.y, event.kind, self.fields.active())
        {
            self.fields.blurred = true;
            self.tour = false;
        }
        Response::Stay
    }
}
