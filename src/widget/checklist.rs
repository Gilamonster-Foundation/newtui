use super::output::is_declared_glyph;
use super::{
    fit, fitted_line, NoticeVisibility, Run, Tone, WidgetContentState, WidgetLine, WidgetNotice,
    WidgetNoticeKind, WidgetOutput,
};

/// Columns of step text the numbered layout keeps before it drops the numbers.
const MIN_TEXT: usize = 16;

/// Where one step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum StepState {
    /// Not started.
    #[default]
    Todo,
    /// Being worked on now.
    Active,
    /// Finished.
    Done,
    /// Stopped without finishing.
    Failed,
}

/// A labelled line under a step, such as the command that checks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepDetail<'a> {
    /// Host vocabulary naming the line; clipped when wider than the text column.
    pub label: &'a str,
    /// The line's content, wrapped under its step.
    pub text: &'a str,
}

/// One step of a checklist. The widget numbers steps in the order supplied.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChecklistStep<'a> {
    /// Where the step stands.
    pub state: StepState,
    /// What the step is; wrapped at spaces, never truncated.
    pub text: &'a str,
    /// Labelled lines shown under the step, in order.
    pub details: Vec<StepDetail<'a>>,
}

impl<'a> ChecklistStep<'a> {
    /// A step with no detail lines.
    #[must_use]
    pub fn new(state: StepState, text: &'a str) -> Self {
        Self {
            state,
            text,
            details: Vec::new(),
        }
    }

    /// Append a labelled line.
    #[must_use]
    pub fn detail(mut self, label: &'a str, text: &'a str) -> Self {
        self.details.push(StepDetail { label, text });
        self
    }
}

/// Rows a checklist needs at `width` to show every step: its header and body.
#[must_use]
pub fn checklist_height(steps: &[ChecklistStep<'_>], width: usize) -> usize {
    body(steps, width).lines.len() + 1
}

/// Build a progress header over numbered, word-wrapped steps.
///
/// A height below [`checklist_height`] keeps the header and shows the body
/// rows from the active step on; a height of one is a one-line summary.
#[must_use]
pub fn checklist(
    title: &str,
    steps: &[ChecklistStep<'_>],
    width: usize,
    height: usize,
) -> WidgetOutput {
    let body = body(steps, width);
    let room = height.saturating_sub(1);
    let total = body.lines.len();
    let start = body.focus.min(total.saturating_sub(room));
    let after = total.saturating_sub(start + room);

    let mut lines = Vec::with_capacity(height);
    if height > 0 {
        lines.push(header(title, steps, width));
    }
    lines.extend(body.lines.into_iter().skip(start).take(room));
    lines.resize(height, WidgetLine::plain(" ".repeat(width)));

    // Wrapped text reads its whitespace as spaces; a title or label does not.
    let escaped = |text: &str, wrapped: bool| {
        text.chars()
            .filter(|glyph| !(is_declared_glyph(*glyph) || wrapped && glyph.is_whitespace()))
            .count()
    };
    let escaped = steps.iter().fold(escaped(title, false), |count, step| {
        step.details
            .iter()
            .fold(count + escaped(step.text, true), |count, detail| {
                count + escaped(detail.label, false) + escaped(detail.text, true)
            })
    });
    let kinds = [
        steps.is_empty().then_some(WidgetNoticeKind::ContentState {
            state: WidgetContentState::Empty,
        }),
        body.fallback
            .map(|rendered| WidgetNoticeKind::LayoutFallback {
                requested: "numbered",
                rendered,
            }),
        (start + after > 0).then_some(WidgetNoticeKind::OmittedRows {
            before: start,
            after,
        }),
        (escaped > 0).then_some(WidgetNoticeKind::GlyphReplacements { count: escaped }),
    ];
    WidgetOutput {
        lines,
        notices: kinds
            .into_iter()
            .flatten()
            .map(|kind| WidgetNotice {
                kind,
                visibility: NoticeVisibility::Hidden,
            })
            .collect(),
    }
}

/// A step's row mark, its cell in the header strip, and its two tones.
struct Mark {
    row: char,
    strip: char,
    tone: Tone,
    text: Tone,
}

fn mark(state: StepState) -> Mark {
    let (row, strip, tone, text) = match state {
        StepState::Todo => ('\u{b7}', '\u{b7}', Tone::Muted, Tone::Plain),
        StepState::Active => ('\u{2192}', '\u{2592}', Tone::Accent, Tone::Accent),
        StepState::Done => ('\u{2713}', '\u{2588}', Tone::Healthy, Tone::Muted),
        StepState::Failed => ('\u{2717}', '\u{2717}', Tone::Critical, Tone::Critical),
    };
    Mark {
        row,
        strip,
        tone,
        text,
    }
}

/// `title  strip  done/total`. The count outlasts the strip, and the strip
/// outlasts the title, as the width shrinks.
fn header(title: &str, steps: &[ChecklistStep<'_>], width: usize) -> WidgetLine {
    let done = steps
        .iter()
        .filter(|step| step.state == StepState::Done)
        .count();
    let count = format!("{done}/{}", steps.len());
    let mut used = count.len();
    let strip = !steps.is_empty() && used + steps.len() + 2 <= width;
    if strip {
        used += steps.len() + 2;
    }
    let title_width = title.chars().count().min(width.saturating_sub(used + 2));

    let mut runs = Vec::with_capacity(steps.len() + 4);
    if title_width > 0 {
        runs.push(Run::new(fit(title, title_width), Tone::Label));
        runs.push(Run::new("  ", Tone::Plain));
    }
    if strip {
        runs.extend(steps.iter().map(|step| {
            let mark = mark(step.state);
            Run::new(mark.strip, mark.tone)
        }));
        runs.push(Run::new("  ", Tone::Plain));
    }
    let tone = if steps.iter().any(|step| step.state == StepState::Failed) {
        Tone::Critical
    } else if done == steps.len() && done > 0 {
        Tone::Healthy
    } else {
        Tone::Plain
    };
    runs.push(Run::new(count, tone));
    fitted_line(runs, width)
}

struct Body {
    lines: Vec<WidgetLine>,
    /// First row of the step a short viewport must keep: the active one,
    /// else the first failed, else the first not started.
    focus: usize,
    /// The layout used when the numbered one does not fit.
    fallback: Option<&'static str>,
}

fn body(steps: &[ChecklistStep<'_>], width: usize) -> Body {
    let digits = steps.len().to_string().len();
    let (indent, fallback) = if width >= digits + 4 + MIN_TEXT {
        (digits + 4, None)
    } else if width >= 3 {
        (2, Some("compact"))
    } else {
        (0, Some("marks"))
    };
    let focused = [StepState::Active, StepState::Failed, StepState::Todo]
        .iter()
        .find_map(|state| steps.iter().position(|step| step.state == *state));
    let room = width.saturating_sub(indent);
    let pad = |columns: usize| Run::new(" ".repeat(columns), Tone::Plain);

    let mut lines = Vec::new();
    let mut focus = 0;
    for (index, step) in steps.iter().enumerate() {
        if focused == Some(index) {
            focus = lines.len();
        }
        let mark = mark(step.state);
        let mut gutter = vec![Run::new(mark.row, mark.tone)];
        if indent == 0 {
            lines.push(fitted_line(gutter, width));
            continue;
        }
        gutter.push(Run::new(
            if fallback.is_none() {
                format!(" {:>digits$}. ", index + 1)
            } else {
                " ".to_string()
            },
            Tone::Muted,
        ));
        for (row, text) in wrap(step.text, room, room).into_iter().enumerate() {
            let mut runs = if row == 0 {
                std::mem::take(&mut gutter)
            } else {
                vec![pad(indent)]
            };
            runs.push(Run::new(text, mark.text));
            lines.push(fitted_line(runs, width));
        }
        let tone = if step.state == StepState::Failed {
            Tone::Caution
        } else {
            Tone::Muted
        };
        // A continuation row hangs two columns in, where there is room to spare.
        let hang = if room > 8 { 2 } else { 0 };
        for detail in &step.details {
            let first = room.saturating_sub(detail.label.chars().count() + 1);
            for (row, text) in wrap(detail.text, first, room - hang)
                .into_iter()
                .enumerate()
            {
                let mut runs = if row == 0 {
                    vec![pad(indent), Run::new(detail.label, Tone::Label), pad(1)]
                } else {
                    vec![pad(indent + hang)]
                };
                runs.push(Run::new(text, tone));
                lines.push(fitted_line(runs, width));
            }
        }
    }
    Body {
        lines,
        focus,
        fallback,
    }
}

/// Break text into a row of `first` columns and then rows of `rest`.
///
/// A break falls on a space, which it consumes; every other character is
/// kept, so a word longer than a row is split. Other whitespace reads as a
/// space, so a newline in host text flows with the words around it.
fn wrap(text: &str, first: usize, rest: usize) -> Vec<String> {
    let glyphs: Vec<char> = text
        .chars()
        .map(|glyph| if glyph.is_whitespace() { ' ' } else { glyph })
        .collect();
    let mut rows = Vec::new();
    let mut at = 0;
    loop {
        let left = &glyphs[at..];
        let room = if rows.is_empty() { first } else { rest.max(1) };
        if left.len() <= room {
            rows.push(left.iter().collect());
            return rows;
        }
        if room == 0 {
            rows.push(String::new());
            continue;
        }
        let space = left[..=room]
            .iter()
            .rposition(|glyph| *glyph == ' ')
            .filter(|space| *space > 0);
        let (take, skip) = space.map_or((room, 0), |space| (space, 1));
        rows.push(left[..take].iter().collect());
        at += take + skip;
    }
}
