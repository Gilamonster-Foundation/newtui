//! Translate between the host's UTF-8 offsets and logical row/character pairs.
//! Left, Right, Backspace and Delete operate on whole grapheme clusters.
use super::{Editor, Input, Key, Mode};
use ratatui_textarea::{CursorMove, DataCursor, TextArea};
use unicode_segmentation::UnicodeSegmentation;

impl Editor {
    fn normalized(&self, text: &str) -> String {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if self.multiline {
            text
        } else {
            text.replace('\n', " ")
        }
    }

    /// Replace the value and clear its undo history. Vi retains its mode.
    pub fn set_text(&mut self, text: &str) {
        let text = self.normalized(text);
        self.area = TextArea::new(text.split('\n').map(str::to_owned).collect());
        self.apply_style();
        self.area.move_cursor(CursorMove::Bottom);
        self.area.move_cursor(CursorMove::End);
        self.cx_pending = false;
        self.vi.reset_for_new_line();
    }

    /// Insert literal text as one paste. Newlines and command-looking text
    /// never submit a form, run a command or leave the container.
    pub fn insert(&mut self, text: &str) {
        if !text.is_empty() {
            self.area.insert_str(self.normalized(text));
            self.cancel_selection();
        }
    }

    /// Full value including line breaks and any final empty row.
    #[must_use]
    pub fn text(&self) -> String {
        self.area.lines().join("\n")
    }

    /// Unwrapped logical lines for host-specific presentation.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        self.area.lines()
    }

    /// Zero-based logical row and Unicode scalar column.
    #[must_use]
    pub fn cursor(&self) -> (usize, usize) {
        let DataCursor(row, column) = self.area.cursor();
        (row, column)
    }

    /// Position in the UTF-8 string returned by [`Self::text`].
    #[must_use]
    pub fn cursor_byte(&self) -> usize {
        self.offset(self.cursor())
    }

    /// Half-open UTF-8 range for drawing the selection in a host's custom view.
    #[must_use]
    pub fn selection_bytes(&self) -> Option<std::ops::Range<usize>> {
        self.selection()
            .map(|(a, b)| self.offset(a)..self.offset(b))
    }

    fn offset(&self, (row, col): (usize, usize)) -> usize {
        let lines = self.lines();
        lines[..row].iter().map(|s| s.len() + 1).sum::<usize>() + byte(&lines[row], col)
    }

    /// Place the cursor at a grapheme boundary, cancelling any unfinished
    /// motion or keyboard prefix. Out-of-range positions,
    /// including those that cannot fit in the backend's jump, leave it alone.
    pub fn set_cursor_byte(&mut self, offset: usize) -> bool {
        let Some(pos) = self.position(offset) else {
            return false;
        };
        self.cancel_selection();
        if self.ex().is_none() && !self.confirming() {
            self.vi.reset_for_new_line();
            self.cx_pending = false;
        }
        jump(&mut self.area, pos);
        true
    }

    pub(super) fn place(&mut self, row: usize, col: usize) -> bool {
        let line = &self.lines()[row];
        let pos = byte(line, col);
        // A terminal may report the second cell of a wide cluster.
        let boundary = if pos == line.len() {
            pos
        } else {
            line.grapheme_indices(true)
                .take_while(|(i, _)| *i <= pos)
                .last()
                .map_or(0, |(i, _)| i)
        };
        let offset = self.offset((row, 0)) + boundary;
        self.set_cursor_byte(offset)
    }

    /// Select between UTF-8 boundaries, placing the cursor at `caret`.
    /// Invalid endpoints leave both the selection and its direction intact.
    pub fn select_bytes(&mut self, anchor: usize, caret: usize) -> bool {
        let (Some(start), Some(end)) = (self.position(anchor), self.position(caret)) else {
            return false;
        };
        self.cancel_selection();
        jump(&mut self.area, start);
        self.area.start_selection();
        jump(&mut self.area, end);
        true
    }

    /// Deselect without modifying text.
    pub fn cancel_selection(&mut self) {
        self.area.cancel_selection();
        if self.vi.mode == Mode::Visual {
            self.vi.mode = Mode::Normal;
        }
    }

    fn position(&self, mut offset: usize) -> Option<DataCursor> {
        for (row, line) in self.lines().iter().enumerate() {
            if offset <= line.len() {
                if offset != line.len() && !line.grapheme_indices(true).any(|(n, _)| n == offset) {
                    return None;
                }
                let col = line[..offset].chars().count();
                if u16::try_from(row).is_err() || u16::try_from(col).is_err() {
                    return None;
                }
                return Some(DataCursor(row, col));
            }
            offset -= line.len() + 1;
        }
        None
    }

    pub(super) fn cut_line(&mut self) {
        if !self.area.is_selecting() {
            let row = self.area.cursor().0;
            jump(&mut self.area, DataCursor(row, 0));
            self.area.start_selection();
            if row + 1 < self.lines().len() {
                jump(&mut self.area, DataCursor(row + 1, 0));
            } else {
                let end = self.lines()[row].chars().count();
                jump(&mut self.area, DataCursor(row, end));
            }
        }
        self.area.cut();
        self.area.cancel_selection();
    }

    /// Current selection in logical rows and columns, if any.
    #[must_use]
    pub fn selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.area.selection_range()
    }
}

fn byte(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(n, _)| n)
}

pub(super) fn jump(ta: &mut TextArea, DataCursor(row, col): DataCursor) {
    if let (Ok(row), Ok(col)) = (u16::try_from(row), u16::try_from(col)) {
        ta.move_cursor(CursorMove::Jump(row, col));
    }
}

pub(super) fn step(ta: &mut TextArea, forward: bool) {
    let DataCursor(row, col) = ta.cursor();
    let line = &ta.lines()[row];
    let offset = byte(line, col);
    let movement = if forward {
        CursorMove::Forward
    } else {
        CursorMove::Back
    };
    let width = if forward {
        line[offset..].graphemes(true).next()
    } else {
        line[..offset].graphemes(true).next_back()
    }
    .map_or(1, |g| g.chars().count());
    for _ in 0..width {
        ta.move_cursor(movement);
    }
}

pub(super) fn delete(ta: &mut TextArea, forward: bool) -> bool {
    if !ta.is_selecting() {
        let from = ta.cursor();
        ta.start_selection();
        step(ta, forward);
        if from == ta.cursor() {
            ta.cancel_selection();
            return false;
        }
    }
    ta.delete_char()
}

pub(super) fn type_key(ta: &mut TextArea, input: Input) {
    match (input.key, input.ctrl, input.alt) {
        (Key::Left | Key::Right, false, false) | (Key::Char('b' | 'f'), true, false) => {
            if input.shift {
                if !ta.is_selecting() {
                    ta.start_selection();
                }
            } else {
                ta.cancel_selection();
            }
            step(ta, matches!(input.key, Key::Right | Key::Char('f')));
        }
        (Key::Backspace | Key::Delete, false, false) => {
            delete(ta, input.key == Key::Delete);
        }
        _ => {
            ta.input(input);
        }
    }
}
