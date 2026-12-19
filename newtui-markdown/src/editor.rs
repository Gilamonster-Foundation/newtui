use newtui::Key;
use ratatui::{layout::Rect, Frame};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Plain source editor. Offsets are UTF-8 byte offsets at grapheme boundaries.
/// Reuse the file's newline convention without normalizing untouched lines.
pub struct MarkdownEditor {
    text: String,
    pos: usize,
    newline: &'static str,
}

impl MarkdownEditor {
    pub fn new(source: &str) -> Self {
        Self {
            text: source.into(),
            pos: 0,
            newline: if source.contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            },
        }
    }

    pub fn source(&self) -> &str {
        &self.text
    }
    pub fn cursor(&self) -> usize {
        self.pos
    }

    fn start(&self, pos: usize) -> usize {
        self.text[..pos].rfind('\n').map_or(0, |i| i + 1)
    }

    fn end(&self, pos: usize) -> usize {
        self.text[pos..].find('\n').map_or(self.text.len(), |i| {
            let at = pos + i;
            at - usize::from(self.text[..at].ends_with('\r'))
        })
    }

    fn vertical(&mut self, down: bool) {
        let start = self.start(self.pos);
        let next = if down {
            let Some(i) = self.text[self.pos..].find('\n') else {
                return;
            };
            self.pos + i + 1
        } else if start == 0 {
            return;
        } else {
            self.start(start - 1)
        };
        let col = self.text[start..self.pos].graphemes(true).count();
        self.pos = next
            + self.text[next..self.end(next)]
                .graphemes(true)
                .take(col)
                .map(str::len)
                .sum::<usize>();
    }

    fn prev(&self) -> usize {
        self.text[..self.pos]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn next(&self) -> usize {
        self.pos
            + self.text[self.pos..]
                .graphemes(true)
                .next()
                .map_or(0, str::len)
    }

    /// True only when a source edit took place. Ctrl+D deletes forward.
    pub fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Left => self.pos = self.prev(),
            Key::Right => self.pos = self.next(),
            Key::Up | Key::Down => self.vertical(key == Key::Down),
            Key::Home => self.pos = self.start(self.pos),
            Key::End => self.pos = self.end(self.pos),
            _ => {
                match key {
                    Key::Char(c) if !c.is_control() => {
                        self.text.insert(self.pos, c);
                        self.pos += c.len_utf8();
                    }
                    Key::Enter => {
                        self.text.insert_str(self.pos, self.newline);
                        self.pos += self.newline.len();
                    }
                    Key::Backspace if self.pos > 0 => {
                        let old = self.pos;
                        self.pos = self.prev();
                        self.text.drain(self.pos..old);
                    }
                    Key::Ctrl('d') if self.pos < self.text.len() => {
                        self.text.drain(self.pos..self.next());
                    }
                    _ => return false,
                }
                // An edit can join a combining mark or a ZWJ sequence across
                // the splice. Move out of that cluster before the next input.
                self.pos = self
                    .text
                    .grapheme_indices(true)
                    .find(|&(i, _)| i >= self.pos)
                    .map_or(self.text.len(), |(i, _)| i);
                return true;
            }
        }
        false
    }

    pub(crate) fn draw(&self, frame: &mut Frame<'_>, area: Rect) {
        if area.is_empty() {
            return;
        }
        let start = self.start(self.pos);
        let mut first = start;
        let mut row = 0;
        while row + 1 < area.height && first > 0 {
            first = self.start(first - 1);
            row += 1;
        }
        // Keep offsets as usize even for source lines longer than 65535 cells.
        let before = &self.text[start..self.pos];
        let mut x = before.width();
        let mut left = 0;
        for g in before.graphemes(true) {
            if x < area.width as usize {
                break;
            }
            left += g.len();
            x = x.saturating_sub(g.width());
        }
        for (y, line) in (area.y..area.bottom()).zip(self.text[first..].split('\n')) {
            let line = if y == area.y + row {
                &line[left..]
            } else {
                line
            };
            frame.buffer_mut().set_stringn(
                area.x,
                y,
                line.trim_end_matches('\r'),
                area.width.into(),
                ratatui::style::Style::default(),
            );
        }
        frame.set_cursor_position((
            area.x + x.min(usize::from(area.width - 1)) as u16,
            area.y + row,
        ));
    }
}
