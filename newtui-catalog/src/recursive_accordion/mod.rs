//! A recursive Accordion demo. The release and graphs are entirely simulated.
mod charts;
mod controls;
#[cfg(test)]
mod tests;
mod tree;

use charts::Simulation;
use newtui::Key;
use ratatui::{
    layout::{Constraint::*, Layout, Margin, Rect},
    style::{Color, Stylize},
    text::Line,
    widgets::Block,
    Frame,
};
use tree::Group;

const BG: Color = Color::Rgb(13, 21, 36);
const PANEL: Color = Color::Rgb(29, 44, 66);
const INK: Color = Color::Rgb(222, 233, 249);
const SUB: Color = Color::Rgb(146, 168, 197);
const AQUA: Color = Color::Rgb(90, 231, 204);
const BLUE: Color = Color::Rgb(121, 197, 255);
const GOLD: Color = Color::Rgb(255, 199, 116);
const CORAL: Color = Color::Rgb(255, 133, 137);
const LILAC: Color = Color::Rgb(196, 160, 255);

pub(super) struct Demo {
    root: Group,
    sim: Simulation,
}

impl Demo {
    pub(super) fn new() -> Self {
        Self {
            root: Group::dashboard(),
            sim: Simulation::default(),
        }
    }

    pub(super) fn advance(&mut self, ticks: usize) -> bool {
        if self.sim.paused || ticks == 0 {
            return false;
        }
        // Two 250 ms catalog ticks per column of history.
        let previous = self.sim.ticks / 2;
        self.sim.ticks = self.sim.ticks.wrapping_add(ticks);
        self.sim.ticks / 2 != previous
    }

    /// True returns control to the catalog. Text input belongs to the child.
    pub(super) fn key(&mut self, key: Key) -> bool {
        (key == Key::Char('q') && self.root.at_header()) || self.root.key(key, &mut self.sim)
    }

    pub(super) fn draw(&mut self, f: &mut Frame<'_>) {
        f.render_widget(Block::default().bg(BG).fg(INK), f.area());
        let canvas = f.area().inner(Margin::new(1, 0));
        let [title, trail, body, focus, keys] =
            Layout::vertical([Length(1), Length(2), Min(0), Length(1), Length(1)]).areas(canvas);
        // Leave the focus chain intact when a pane is briefly hidden.
        if body.height < 4 || body.width < 14 {
            f.render_widget("Enlarge pane".fg(SUB), f.area());
            return;
        }
        let live = if self.sim.paused {
            "Ⅱ  PAUSED".fg(GOLD)
        } else {
            "●  LIVE".fg(AQUA)
        };
        f.render_widget(
            Line::from(vec![
                " NEWTUI ".bg(AQUA).fg(BG).bold(),
                "   Recursive Accordion".fg(INK).bold(),
                "    /    Edge rollout".fg(SUB),
            ]),
            title,
        );
        if title.width >= 75 {
            f.render_widget(
                Line::from(vec!["SIMULATED   ".fg(SUB), live]).right_aligned(),
                title,
            );
        }
        self.root.measure(body.height.into(), &self.sim);
        let (path, hint) = self.root.guide();
        f.render_widget(
            Line::from(vec![" Focus   ".fg(SUB), path.fg(AQUA).bold()]),
            trail,
        );
        self.root.draw(f, body, 0, true, &self.sim);
        f.render_widget(Block::default().bg(PANEL), focus);
        f.render_widget(Line::from(vec![" ◆  ".fg(GOLD), hint.fg(INK)]), focus);
        f.render_widget(
            Line::from(vec![
                " Esc ".fg(AQUA),
                "back    ".fg(SUB),
                "p ".fg(AQUA),
                "pause at a header    ".fg(SUB),
                "F1 ".fg(AQUA),
                "catalog    ".fg(SUB),
                "F4 ".fg(AQUA),
                "reset    ".fg(SUB),
                "In memory only".fg(SUB),
            ]),
            keys,
        );
    }
}
