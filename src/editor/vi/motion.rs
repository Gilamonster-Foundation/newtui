use super::step;
use crate::editor::buffer::jump;
use ratatui_textarea::{CursorMove, DataCursor, TextArea};
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn char_search(ta: &mut TextArea, kind: char, target: char) {
    let DataCursor(row, col) = ta.cursor();
    let chars: Vec<char> = ta.lines()[row].chars().collect();
    let dest = match kind {
        'f' => (col + 1..chars.len()).find(|&i| chars[i] == target),
        't' => (col + 1..chars.len())
            .find(|&i| chars[i] == target)
            .map(|i| i - 1),
        'F' => (0..col).rev().find(|&i| chars[i] == target),
        'T' => (0..col).rev().find(|&i| chars[i] == target).map(|i| i + 1),
        _ => None,
    };
    if let Some(i) = dest {
        jump(ta, DataCursor(row, i));
    }
}

/// The opposite search kind, for `,` (repeat reversed): `f`↔`F`, `t`↔`T`.
pub(super) fn reverse_find(kind: char) -> char {
    match kind {
        'f' => 'F',
        'F' => 'f',
        't' => 'T',
        'T' => 't',
        other => other,
    }
}

pub(super) fn is_motion(c: char) -> bool {
    matches!(
        c,
        'h' | 'l' | 'j' | 'k' | 'w' | 'W' | 'b' | 'B' | 'e' | 'E' | '0' | '^' | '$' | 'G'
    )
}

/// `TextArea` selections are half-open. On a nonblank, `cw` ends just
/// past this word even at its last character. On spaces it follows `w`.
pub(super) fn operator_motion(ta: &mut TextArea, op: char, target: char, n: usize) {
    let DataCursor(row, col) = ta.cursor();
    if op == 'c'
        && matches!(target, 'w' | 'W')
        && ta.lines()[row]
            .chars()
            .nth(col)
            .is_some_and(|c| !c.is_whitespace())
    {
        jump(ta, change_end(ta, target == 'W', n));
        return;
    }
    apply_motion(ta, target, n);
    if matches!(target, 'e' | 'E') {
        let DataCursor(row, col) = ta.cursor();
        if ta.lines()[row].chars().nth(col).is_some() {
            step(ta, true);
        }
    }
}

/// A lowercase word separates punctuation from identifiers. An uppercase
/// WORD includes every nonblank. Scan only to the last requested word.
fn change_end(ta: &TextArea, big: bool, mut remaining: usize) -> DataCursor {
    let mut end = ta.cursor();
    let DataCursor(row, mut col) = end;
    for (r, line) in ta.lines().iter().enumerate().skip(row) {
        let mut previous = None;
        let mut column = 0;
        for cluster in line.graphemes(true) {
            column += cluster.chars().count();
            if column <= col {
                continue;
            }
            if cluster.starts_with(char::is_whitespace) {
                if remaining == 0 {
                    return end;
                }
                previous = None;
                continue;
            }
            let punctuation =
                !big && cluster.starts_with(|c: char| c.is_ascii_punctuation() && c != '_');
            if previous != Some(punctuation) {
                if remaining == 0 {
                    return end;
                }
                remaining -= 1;
                previous = Some(punctuation);
            }
            end = DataCursor(r, column);
        }
        if remaining == 0 {
            break;
        }
        col = 0;
    }
    end
}

pub(super) fn apply_motion(ta: &mut TextArea, c: char, n: usize) {
    let mv = match c {
        'h' => CursorMove::Back,
        'l' => CursorMove::Forward,
        'j' => CursorMove::Down,
        'k' => CursorMove::Up,
        'w' | 'W' => CursorMove::WordForward,
        'b' | 'B' => CursorMove::WordBack,
        'e' | 'E' => CursorMove::WordEnd,
        '0' | '^' => CursorMove::Head,
        '$' => CursorMove::End,
        'G' => CursorMove::Bottom,
        _ => return,
    };
    for _ in 0..n {
        let old = ta.cursor();
        match mv {
            CursorMove::Back => step(ta, false),
            CursorMove::Forward => step(ta, true),
            _ => ta.move_cursor(mv),
        }
        if old == ta.cursor() {
            break;
        }
    }
}
