//! Translate the outer frame into runtime coordinates. Only the prompt's
//! custom wrapping and the host-owned table need a second projection.
use super::{Action, Effect, Focus, Key, Kind, Scene, Slot};
use crate::live::text::{clip, locate, wrap};
use newtui::components::{accordion::Command, fold_list::FoldRow};
use ratatui::crossterm::event::{MouseButton, MouseEventKind};

impl Scene {
    pub(in crate::live) fn pointer(
        &mut self,
        x: u16,
        y: u16,
        kind: MouseEventKind,
        blurred: bool,
    ) -> bool {
        let size = self.frame();
        let Some(y) = y.checked_sub(size.help as u16) else {
            return false;
        };
        let row = usize::from(y);
        let history = (size.banner..size.banner + size.body).contains(&row);
        let plan = (size.banner + size.body..size.banner + size.body + size.plan).contains(&row);
        let line = if history {
            self.history().layout().get(row - size.banner).copied()
        } else {
            None
        };
        if matches!(kind, MouseEventKind::ScrollUp | MouseEventKind::ScrollDown) {
            let slot = if history {
                Slot::Body
            } else if plan {
                Slot::AboveInput
            } else {
                return false;
            };
            if !self.ui.visit(self.def.id(slot)) {
                return false;
            }
            if let Some(FoldRow::Body { item, .. } | FoldRow::Header { item, .. }) = line {
                self.select_item(item);
            }
            self.key(if kind == MouseEventKind::ScrollUp {
                Key::Up
            } else {
                Key::Down
            });
            return true;
        }
        if kind != MouseEventKind::Down(MouseButton::Left) || row < size.banner {
            return false;
        }
        let inactive = blurred || self.focus() != Focus::Input;
        if !history
            && (plan || self.ready())
            && self.focus() == Focus::History
            && self.history().focused_child().is_some()
        {
            self.ui.back();
        }
        let intent = self.ui.click(x, y);
        match intent.effect {
            Effect::Pointer { column, row } if self.focus() == Focus::Input => {
                if self.editor.confirming() || self.editor.ex().is_some() {
                    return true;
                }
                let text = self.editor.text();
                let rows = wrap(&text, size.width.saturating_sub(6));
                if let Some(line) = rows.get(row) {
                    let mut cell = usize::from(column).saturating_sub(4);
                    let cursor = self.editor.cursor_byte();
                    if inactive && locate(&rows, cursor) == row && !text.is_empty() {
                        use unicode_width::UnicodeWidthStr;
                        if cell > line.text[..cursor - line.start].width() {
                            cell -= 1;
                        }
                    }
                    self.editor
                        .set_cursor_byte(line.start + clip(line.text, cell).len());
                }
                self.notice = None;
                self.measure();
                true
            }
            Effect::List(Action::Expansion { .. }) => {
                self.apply(self.focus(), intent);
                true
            }
            Effect::Unhandled => {
                let Some(FoldRow::Body { item, line, .. }) = line else {
                    return false;
                };
                if self.entries[item].kind != Kind::Table || !self.ui.visit(self.def.id(Slot::Body))
                {
                    return false;
                }
                self.select_item(item);
                self.ui.list_command(Command::EnterChild);
                let address = self.address(&self.entries[item].item.id);
                self.ui.remember(&address, line);
                self.measure();
                true
            }
            _ => false,
        }
    }

    fn select_item(&mut self, item: usize) {
        if self.history().selected_id() != Some(&self.entries[item].item.id) {
            self.ui.list_command(Command::Select(item));
        }
    }
}
