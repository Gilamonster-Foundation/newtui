//! **Every glyph a widget may emit takes exactly one column.**
//!
//! A widget measures width by counting codepoints, so its alphabet is a claim
//! about a terminal: each member is one column wide. The table that states it
//! is hand-written, because the core has no runtime dependency. This asks a
//! real width table whether the claim is true.

use newtui::declared_glyph_or_replacement;
use unicode_width::UnicodeWidthChar;

fn declared(glyph: char) -> bool {
    declared_glyph_or_replacement(glyph) == glyph
}

// GUARD: every_declared_glyph_is_one_column — this is a guard; tests/mutations.rs must show it red.
#[test]
fn every_declared_glyph_is_one_column() {
    let mut count = 0;
    for glyph in (0..=u32::from(char::MAX)).filter_map(char::from_u32) {
        if declared(glyph) {
            assert_eq!(
                glyph.width(),
                Some(1),
                "U+{:04X} is declared but is not one column",
                u32::from(glyph)
            );
            count += 1;
        }
    }
    // Anti-vacuous: a table that declares nothing passes the loop above.
    assert!(count > 2_000, "only {count} glyphs are declared");
}

#[test]
fn text_a_model_writes_is_declared_and_wide_or_zero_width_text_is_not() {
    for glyph in "caf\u{e9} na\u{ef}ve \u{2014} \u{2013} \u{2018}\u{2019} \u{201c}\u{201d} \u{2026} \u{2022} \u{2192} \u{21d2} \u{2264} \u{2260} \u{d7} \u{b1} \u{b5} \u{3bb} \u{416} \u{2713} \u{2717} \u{2610} \u{2500} \u{2514} \u{2591} \u{2592} \u{2588} \u{b7} \u{20ac} \u{2122} \u{28ff}".chars() {
        assert!(declared(glyph), "U+{:04X} should be declared", u32::from(glyph));
    }
    for glyph in [
        '\t',        // a control
        '\n',        // a line break
        '\u{a0}',    // a space that is not U+0020
        '\u{ad}',    // a format character
        '\u{301}',   // a combining mark
        '\u{200b}',  // zero width
        '\u{200d}',  // a joiner
        '\u{65e5}',  // CJK, two columns
        '\u{ff21}',  // fullwidth
        '\u{2705}',  // an emoji beside the check marks
        '\u{1f98e}', // an emoji outside the basic plane
    ] {
        assert!(
            !declared(glyph),
            "U+{:04X} must stay outside",
            u32::from(glyph)
        );
    }
}
