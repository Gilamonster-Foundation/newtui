//! Deterministic samples. The applied rollout changes the simulated load.
use super::{Frame, Line, Rect, Stylize, AQUA, BLUE, CORAL, GOLD, LILAC, SUB};
use newtui::{core_grid, heat_meter, ratatui_lines, sparkline, CoreSeries, SparkDirection, Tone};
use ratatui::{
    style::{Color, Style},
    widgets::Paragraph,
};

pub struct Simulation {
    pub ticks: usize,
    pub paused: bool,
    pub share: u8,
    pub site: String,
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            ticks: 0,
            paused: false,
            share: 10,
            site: "west".into(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Chart {
    Cores,
    Inbound,
    Outbound,
}

const CORES: [&str; 8] = ["C00", "C01", "C02", "C03", "C04", "C05", "C06", "C07"];

impl Chart {
    pub fn rows(self) -> usize {
        if matches!(self, Self::Cores) {
            CORES.len() + 2
        } else {
            7
        }
    }

    fn sample(self, sim: &Simulation, lane: usize, age: usize) -> f64 {
        let t = (sim.ticks / 2) as f64 - age as f64;
        let shift = match sim.site.as_str() {
            "west" => 0.0,
            "east" => 2.1,
            _ => 4.5,
        };
        let phase = shift + lane as f64 * 1.7;
        let wave = match self {
            Self::Cores => {
                (t * 0.34 + phase).sin() * 21.0
                    + (t * 0.91 + phase * 1.9).cos() * 13.0
                    + (t * 0.10 + phase * 0.6).sin() * 16.0
            }
            Self::Inbound => {
                (t * 0.15 + phase).sin() * 23.0 + (t * 0.53).cos() * 11.0 + (t * 1.7).sin() * 8.0
            }
            Self::Outbound => {
                (t * 0.23 + phase).cos() * 18.0 + (t * 0.68).sin() * 15.0 + (t * 1.41).sin() * 6.0
                    - 9.0
            }
        };
        (42.0 + f64::from(sim.share) * 0.27 + wave).clamp(3.0, 99.0)
    }

    pub fn status(self, sim: &Simulation) -> String {
        match self {
            Self::Cores => format!("8 cores   /   {}   /   {}% traffic", sim.site, sim.share),
            _ => format!("{:.1} Mb/s", self.sample(sim, 0, 0) * 10.0),
        }
    }

    pub fn draw(self, f: &mut Frame<'_>, area: Rect, skip: usize, sim: &Simulation) {
        let w = usize::from(area.width);
        let series = |lane| {
            (0..w)
                .rev()
                .map(|age| self.sample(sim, lane, age))
                .collect::<Vec<_>>()
        };
        let mut lines = vec![];
        match self {
            Self::Cores => {
                lines.push(Line::from(vec![
                    " CPU   ".fg(SUB),
                    "░  low    ".fg(BLUE),
                    "▒  steady    ".fg(AQUA),
                    "█  busy    ".fg(GOLD),
                    "●  hot".fg(CORAL),
                ]));
                let histories: Vec<_> = (0..CORES.len()).map(series).collect();
                let cores: Vec<_> = CORES
                    .iter()
                    .zip(&histories)
                    .map(|(label, history)| CoreSeries {
                        label,
                        current: history[w - 1],
                        history,
                        maximum: 100.0,
                    })
                    .collect();
                let grid = core_grid(&cores, w, CORES.len());
                for (i, row) in grid.lines.iter().enumerate() {
                    let mut line = Line::default();
                    for (x, ch) in row.text().chars().enumerate() {
                        let color = if x < 4 {
                            SUB
                        } else if x >= w.saturating_sub(5) {
                            heat(cores[i].current)
                        } else {
                            heat(histories[i][x + 5])
                        };
                        line.push_span(ch.to_string().fg(color));
                    }
                    lines.push(line);
                }
            }
            Self::Inbound | Self::Outbound => {
                let data = series(0);
                let now = data[w - 1];
                let (label, tint) = if matches!(self, Self::Inbound) {
                    ("Ingress", BLUE)
                } else {
                    ("Egress", LILAC)
                };
                let meter = heat_meter(
                    "LINK",
                    now,
                    &format!("{now:>2.0}%"),
                    w.saturating_sub(10),
                    1,
                );
                let mut header = Line::from(format!(" {label:<9}").fg(tint).bold());
                header.push_span(meter.lines[0].text().fg(heat(now)));
                lines.push(header);
                let chart = sparkline(&data, 100.0, w, self.rows() - 2, SparkDirection::Up);
                lines.extend(ratatui_lines(&chart, |tone| {
                    Style::default().fg(match tone {
                        Tone::Critical => CORAL,
                        Tone::Caution => GOLD,
                        _ => tint,
                    })
                }));
            }
        }
        f.render_widget(Paragraph::new(lines).scroll((skip as u16, 0)), area);
    }
}

fn heat(value: f64) -> Color {
    if value >= 85.0 {
        CORAL
    } else if value > 66.0 {
        GOLD
    } else if value > 33.0 {
        AQUA
    } else {
        BLUE
    }
}
