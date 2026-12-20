//! Vi normal mode. Keep pending prefixes here so a motion consumes them once.
use super::{
    motion::{apply_motion, char_search, is_motion, reverse_find},
    step, Mode, Pending, Vi,
};
use crate::editor::{
    buffer::{delete, jump},
    Input, Key, Step, Tab,
};
use ratatui_textarea::{CursorMove, TextArea};

impl Vi {
    pub(super) fn normal(&mut self, key: &Input, ta: &mut TextArea, multiline: bool) -> Step {
        let Key::Char(c) = key.key else {
            match key.key {
                Key::Left | Key::Backspace => step(ta, false),
                Key::Right => step(ta, true),
                Key::Up => ta.move_cursor(CursorMove::Up),
                Key::Down => ta.move_cursor(CursorMove::Down),
                _ => {}
            }
            return Step::Continue;
        };
        match self.pending {
            Pending::Replace => {
                delete(ta, true);
                ta.insert_char(c);
                step(ta, false);
                self.pending = Pending::None;
                Step::Continue
            }
            Pending::G => {
                self.pending = Pending::None;
                let n = std::mem::take(&mut self.count);
                match c {
                    'g' => {
                        self.record_jump(ta); // gg is a jump
                        ta.move_cursor(CursorMove::Top);
                    }
                    't' => {
                        return Step::Tab(if n == 0 { Tab::Next } else { Tab::Goto(n) });
                    }
                    'T' => return Step::Tab(Tab::Prev(n.max(1))),
                    _ => {}
                }
                Step::Continue
            }
            Pending::Op(op) => {
                self.apply_operator(op, c, ta);
                self.pending = Pending::None;
                Step::Continue
            }
            Pending::Find(kind) => {
                self.pending = Pending::None;
                self.last_find = Some((kind, c));
                char_search(ta, kind, c);
                Step::Continue
            }
            Pending::None => self.command(ta, c, multiline),
        }
    }

    fn command(&mut self, ta: &mut TextArea, c: char, multiline: bool) -> Step {
        if c.is_ascii_digit() && !(c == '0' && self.count == 0) {
            self.count = self
                .count
                .saturating_mul(10)
                .saturating_add(c as usize - '0' as usize);
            return Step::Continue;
        }
        if is_motion(c) {
            let n = self.take_count();
            if c == 'G' {
                self.record_jump(ta); // G is a jump
            }
            apply_motion(ta, c, n);
            return Step::Continue;
        }
        if c == 'g' {
            self.pending = Pending::G;
            return Step::Continue;
        }
        if matches!(c, 'd' | 'c' | 'y') {
            self.pending = Pending::Op(c);
            return Step::Continue;
        }
        let n = self.take_count();
        self.edit(ta, c, n, multiline);
        Step::Continue
    }

    fn edit(&mut self, ta: &mut TextArea, c: char, n: usize, multiline: bool) {
        match c {
            'v' => {
                ta.start_selection();
                step(ta, true);
                self.mode = Mode::Visual;
            }
            'i' => self.mode = Mode::Insert,
            'I' => {
                ta.move_cursor(CursorMove::Head);
                self.mode = Mode::Insert;
            }
            'a' => {
                step(ta, true);
                self.mode = Mode::Insert;
            }
            'A' => {
                ta.move_cursor(CursorMove::End);
                self.mode = Mode::Insert;
            }
            'o' if multiline => {
                ta.move_cursor(CursorMove::End);
                ta.insert_newline();
                self.mode = Mode::Insert;
            }
            'O' if multiline => {
                ta.move_cursor(CursorMove::Head);
                ta.insert_newline();
                ta.move_cursor(CursorMove::Up);
                self.mode = Mode::Insert;
            }
            'x' | 'X' | 's' => {
                for _ in 0..n {
                    if !delete(ta, c != 'X') {
                        break;
                    }
                }
                if c == 's' {
                    self.mode = Mode::Insert;
                }
            }
            'D' => {
                ta.delete_line_by_end();
            }
            'C' => {
                ta.delete_line_by_end();
                self.mode = Mode::Insert;
            }
            'J' => {
                let joins = n.saturating_sub(1).max(1);
                for _ in 0..joins {
                    if ta.cursor().0 + 1 >= ta.lines().len() {
                        break;
                    }
                    ta.move_cursor(CursorMove::End);
                    ta.insert_char(' ');
                    ta.delete_next_char(); // remove the line break → pull next line up
                }
            }
            'S' => {
                ta.move_cursor(CursorMove::Head);
                ta.delete_line_by_end();
                self.mode = Mode::Insert;
            }
            'r' => self.pending = Pending::Replace,
            'u' => {
                ta.undo();
            }
            'p' | 'P' => {
                ta.paste();
            }
            'f' | 'F' | 't' | 'T' => self.pending = Pending::Find(c),
            ';' => {
                if let Some((kind, target)) = self.last_find {
                    char_search(ta, kind, target);
                }
            }
            ',' => {
                if let Some((kind, target)) = self.last_find {
                    char_search(ta, reverse_find(kind), target);
                }
            }
            ':' => self.ex = Some(String::new()),
            _ => self.hint = Some("press i to insert · :help for commands"),
        }
    }

    pub(super) fn visual(&mut self, key: &Input, ta: &mut TextArea) -> Step {
        if key.alt || key.ctrl {
            return Step::Ignored;
        }
        match key.key {
            Key::Esc | Key::Char('v') => ta.cancel_selection(),
            Key::Char('y') => {
                let start = ta.selection_range().map(|range| range.0);
                ta.copy();
                ta.cancel_selection();
                if let Some(pos) = start {
                    jump(ta, pos.into());
                }
            }
            Key::Char('x' | 'd' | 'c') => {
                ta.cut();
            }
            Key::Char(c) if is_motion(c) => {
                apply_motion(ta, c, 1);
                return Step::Continue;
            }
            Key::Left | Key::Right | Key::Up | Key::Down => return self.normal(key, ta, false),
            _ => return Step::Ignored,
        }
        self.mode = if self.insert_normal || key.key == Key::Char('c') {
            Mode::Insert
        } else {
            Mode::Normal
        };
        self.insert_normal = false;
        Step::Continue
    }

    fn apply_operator(&mut self, op: char, target: char, ta: &mut TextArea) {
        let n = self.take_count();
        if target == op {
            match op {
                'c' => {
                    ta.move_cursor(CursorMove::Head);
                    ta.delete_line_by_end();
                    self.mode = Mode::Insert;
                }
                'd' => {
                    ta.move_cursor(CursorMove::Head);
                    ta.delete_line_by_end();
                    ta.delete_next_char();
                }
                'y' => {
                    let start = ta.cursor();
                    ta.move_cursor(CursorMove::Head);
                    ta.start_selection();
                    ta.move_cursor(CursorMove::End);
                    ta.copy();
                    ta.cancel_selection();
                    jump(ta, start);
                }
                _ => {}
            }
            return;
        }
        if !is_motion(target) {
            return;
        }
        let start = ta.cursor();
        ta.start_selection();
        apply_motion(ta, target, n);
        match op {
            'd' => {
                ta.cut();
            }
            'c' => {
                ta.cut();
                self.mode = Mode::Insert;
            }
            'y' => {
                ta.copy();
                ta.cancel_selection();
                jump(ta, start);
            }
            _ => ta.cancel_selection(),
        }
    }
}
