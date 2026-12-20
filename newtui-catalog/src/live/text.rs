//! Wrap at grapheme boundaries. Byte offsets point into the untouched source,
//! so a reader can find the same passage again when the terminal changes.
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

#[cfg(test)]
mod tests {
    use super::*;
    use newtui::editor::{press, Edit, Editor, Key};
    #[test]
    fn wrapping_and_editing_keep_combining_and_wide_clusters_intact() {
        let mut e = Editor::new(Edit::Emacs);
        e.insert("e\u{301}語🦎\n");
        let text = e.text();
        let rows = wrap(&text, 3);
        assert_eq!(
            rows.iter().map(|r| r.text).collect::<Vec<_>>(),
            ["e\u{301}語", "🦎", ""]
        );
        assert_eq!(locate(&rows, e.cursor_byte()), 2);
        e.handle(press(Key::Left));
        e.handle(press(Key::Backspace));
        e.handle(press(Key::Home));
        e.handle(press(Key::Delete));
        assert_eq!(e.text(), "語\n");
    }
}
