//! Wrap at grapheme boundaries. Byte offsets point into the untouched source,
//! so a reader can find the same passage again when the terminal changes.
use newtui::Key;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Debug, Clone, Copy)]
pub struct Row<'a> {
    pub start: usize,
    pub line: usize,
    pub text: &'a str,
}

pub fn wrap(text: &str, width: usize) -> Vec<Row<'_>> {
    let width = width.max(1);
    let mut out = Vec::new();
    let mut base = 0;
    for (line, s) in text.split('\n').enumerate() {
        let (mut start, mut used) = (0, 0);
        let mut word = 0;
        for (i, cluster) in s.grapheme_indices(true) {
            let cells = cluster.width();
            if i > start && used + cells > width {
                let cut = if word > start && !cluster.trim().is_empty() {
                    word
                } else {
                    i
                };
                out.push(Row {
                    start: base + start,
                    line,
                    text: &s[start..cut],
                });
                used = s[cut..i].width();
                start = cut;
            }
            if cluster.trim().is_empty() {
                word = i + cluster.len();
            }
            used += cells;
        }
        out.push(Row {
            start: base + start,
            line,
            text: &s[start..],
        });
        base += s.len() + 1;
    }
    out
}

pub fn locate(rows: &[Row<'_>], byte: usize) -> usize {
    rows.partition_point(|r| r.start <= byte).saturating_sub(1)
}

pub fn clip(s: &str, width: usize) -> &str {
    let mut cells = 0;
    for (i, g) in s.grapheme_indices(true) {
        cells += g.width();
        if cells > width {
            return &s[..i];
        }
    }
    s
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    pub text: String,
    pub cursor: usize,
}

impl Editor {
    pub fn insert(&mut self, text: &str) {
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
    }
    pub fn edit(&mut self, key: Key) {
        match key {
            Key::Char(c) if !c.is_control() => self.insert(&c.to_string()),
            Key::Ctrl('j') => self.insert("\n"),
            Key::Ctrl('u') => *self = Self::default(),
            Key::Left | Key::Backspace => {
                let old = self.cursor;
                self.cursor = self.text[..old]
                    .grapheme_indices(true)
                    .next_back()
                    .map_or(0, |(i, _)| i);
                if key == Key::Backspace {
                    self.text.drain(self.cursor..old);
                }
            }
            Key::Right | Key::Ctrl('d') => {
                let next = self.cursor
                    + self.text[self.cursor..]
                        .graphemes(true)
                        .next()
                        .map_or(0, str::len);
                if key == Key::Right {
                    self.cursor = next;
                } else {
                    self.text.drain(self.cursor..next);
                }
            }
            Key::Home | Key::Ctrl('a') => self.cursor = 0,
            Key::End | Key::Ctrl('e') => self.cursor = self.text.len(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapping_and_editing_keep_combining_and_wide_clusters_intact() {
        let mut e = Editor::default();
        e.insert("e\u{301}語🦎\n");
        let rows = wrap(&e.text, 3);
        assert_eq!(
            rows.iter().map(|r| r.text).collect::<Vec<_>>(),
            ["e\u{301}語", "🦎", ""]
        );
        assert_eq!(locate(&rows, e.cursor), 2);
        e.edit(Key::Left);
        e.edit(Key::Backspace);
        e.edit(Key::Home);
        e.edit(Key::Ctrl('d'));
        assert_eq!(e.text, "語\n");
    }
}
