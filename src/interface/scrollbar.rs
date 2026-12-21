//! One-cell-wide scrollbars. The host uses the same geometry to paint,
//! hit-test and drag the thumb on either axis.
use crate::layout::Rect;

/// Direction along the track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Scroll rows from top to bottom.
    Vertical,
    /// Scroll columns from left to right.
    Horizontal,
}

impl Axis {
    fn position(self, x: u16, y: u16) -> u16 {
        match self {
            Self::Vertical => y,
            Self::Horizontal => x,
        }
    }
}

/// Independently enable each scrollbar with host-supplied glyphs.
/// Both are disabled by default.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Scrollbars {
    /// Along the right border of the dialog.
    pub vertical: Option<Symbols>,
    /// Beneath each overflowing, unwrapped text block.
    pub horizontal: Option<Symbols>,
}

/// One-cell glyphs in the host's terminal. Colors remain up to the painter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Symbols {
    /// Optional arrows toward the start and end, in that order.
    pub arrows: Option<(char, char)>,
    /// Track between the controls.
    pub track: char,
    /// Current position.
    pub thumb: char,
}

impl Symbols {
    /// Resolve one part to the host's symbol.
    #[must_use]
    pub fn glyph(self, part: Part) -> char {
        match part {
            Part::Backward => self.arrows.map_or(self.track, |(a, _)| a),
            Part::Forward => self.arrows.map_or(self.track, |(_, b)| b),
            Part::Track => self.track,
            Part::Thumb => self.thumb,
        }
    }
}

/// The target at a painted cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Step one row up or one column left.
    Backward,
    /// Step one row down or one column right.
    Forward,
    /// Seek to this position.
    Track,
    /// Grab the current position.
    Thumb,
}

/// The visible scrollbar for one frame. Copy it on press to keep the original
/// grab position across redraws, even if the pointer strays outside the gutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scrollbar {
    /// The host's choice of glyphs for this bar.
    pub symbols: Symbols,
    /// Coordinates used for hit testing and dragging.
    pub axis: Axis,
    gutter: Rect,
    first: u16,
    last: u16,
    offset: usize,
    max: usize,
}

impl Scrollbar {
    /// Use the leftmost column or topmost row of the gutter. A fitting block
    /// needs no bar. Preserve two positions before spending cells on arrows.
    #[must_use]
    pub fn new(
        axis: Axis,
        gutter: Rect,
        offset: usize,
        max: usize,
        symbols: Symbols,
    ) -> Option<Self> {
        let mut gutter = gutter.normalized();
        if gutter.width == 0 || gutter.height == 0 || max == 0 {
            return None;
        }
        match axis {
            Axis::Vertical => gutter.width = 1,
            Axis::Horizontal => gutter.height = 1,
        }
        let start = axis.position(gutter.x, gutter.y);
        let length = axis.position(gutter.width, gutter.height);
        let inset = u16::from(symbols.arrows.is_some() && length >= 4);
        Some(Self {
            axis,
            symbols,
            gutter,
            first: start + inset,
            last: start + length - 1 - inset,
            offset: offset.min(max),
            max,
        })
    }

    /// Whole gutter including any arrow cells.
    #[must_use]
    pub fn area(self) -> Rect {
        self.gutter
    }

    /// Absolute row or column of the thumb, rounded to the nearest track cell.
    #[must_use]
    pub fn thumb(self) -> u16 {
        let scaled = self.offset as u128 * u128::from(self.last - self.first);
        let max = self.max as u128;
        self.first + u16::try_from((scaled + max / 2) / max).unwrap_or(self.last - self.first)
    }

    /// Classify a cell, including both arrow controls.
    #[must_use]
    pub fn hit(self, x: u16, y: u16) -> Option<Part> {
        let g = self.gutter;
        if x < g.x || y < g.y || x - g.x >= g.width || y - g.y >= g.height {
            return None;
        }
        let at = self.axis.position(x, y);
        Some(if at < self.first {
            Part::Backward
        } else if at > self.last {
            Part::Forward
        } else if at == self.thumb() {
            Part::Thumb
        } else {
            Part::Track
        })
    }

    /// Invert the thumb projection for a click or drag. Keep the exact
    /// original offset in its own cell even when thousands of rows map there.
    /// Beyond either end of the track, clamp to the corresponding limit.
    #[must_use]
    pub fn seek(self, x: u16, y: u16) -> usize {
        let at = self.axis.position(x, y);
        let thumb = self.thumb();
        if at == thumb {
            return self.offset;
        }
        if at <= self.first {
            return 0;
        }
        if at >= self.last {
            return self.max;
        }
        let span = u128::from(self.last - self.first);
        let scaled = u128::from(at - self.first) * self.max as u128;
        usize::try_from((scaled + span / 2) / span).unwrap_or(self.max)
    }

    /// Seek from the captured thumb. On a wide track with a few hidden
    /// columns, even a one-cell drag should give immediate feedback.
    #[must_use]
    pub fn drag_to(self, x: u16, y: u16) -> usize {
        let at = self.axis.position(x, y);
        let thumb = self.thumb();
        let nearest = self.seek(x, y);
        if at == thumb {
            return self.offset;
        }
        if at < thumb {
            nearest.min(self.offset.saturating_sub(1))
        } else {
            nearest.max(self.offset.saturating_add(1)).min(self.max)
        }
    }
}
