use super::{
    butterfly_history, core_grid, fitted_line, heat_meter, ratio, sparkline, tone_for_ratio,
    CoreSeries, Run, SparkDirection, Tone, WidgetLine, WidgetOutput,
};

/// Smallest rectangle that shows graphs. Anything less gets one row per reading.
const GRAPHS: (usize, usize) = (60, 12);
const MISSING: &str = "n/a";

/// How busy one processor is, in percent.
#[derive(Debug, Clone, Copy, Default)]
pub struct BusySeries<'a> {
    /// Most recent value, or `None` when it was not measured.
    pub current: Option<f64>,
    /// Oldest-to-newest values.
    pub history: &'a [f64],
}

/// One pool of memory. All numbers share `unit`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryPool<'a> {
    /// Amount in use, or `None` when it was not measured.
    pub used: Option<f64>,
    /// Size of the pool, or `None` when it is not known.
    pub capacity: Option<f64>,
    /// Oldest-to-newest amounts in use.
    pub history: &'a [f64],
    /// Unit shown after the numbers.
    pub unit: &'a str,
}

/// Where a GPU keeps its data.
#[derive(Debug, Clone, Copy)]
pub enum GpuMemory<'a> {
    /// The GPU has its own pool, charted beside system memory.
    Separate(MemoryPool<'a>),
    /// The GPU uses the system pool, which is charted once and marked as shared.
    Shared,
}

/// A GPU that the machine has, whether or not it could be measured.
#[derive(Debug, Clone, Copy)]
pub struct MachineGpu<'a> {
    /// How busy the GPU is.
    pub busy: BusySeries<'a>,
    /// The GPU's memory. The host states this; the card never infers it.
    pub memory: GpuMemory<'a>,
}

/// Network traffic. All numbers share `unit`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NetworkSeries<'a> {
    /// Most recent rate sent, or `None` when it was not measured.
    pub sent: Option<f64>,
    /// Most recent rate received, or `None` when it was not measured.
    pub received: Option<f64>,
    /// Oldest-to-newest rates sent.
    pub sent_history: &'a [f64],
    /// Oldest-to-newest rates received.
    pub received_history: &'a [f64],
    /// Rate that fills either side of the chart.
    pub maximum: f64,
    /// Unit shown after the numbers.
    pub unit: &'a str,
}

/// One row of the process list, in the order and format the host chose.
#[derive(Debug, Clone, Copy)]
pub struct ProcessRow<'a> {
    /// Process name, clipped first when space is short.
    pub name: &'a str,
    /// Its measurement, for example `12%`.
    pub value: &'a str,
}

/// Everything one machine card shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct MachineCard<'a> {
    /// Name of the machine.
    pub name: &'a str,
    /// How busy the whole CPU is.
    pub cpu: BusySeries<'a>,
    /// Individual cores. Empty when they were not measured.
    pub cores: &'a [CoreSeries<'a>],
    /// System memory.
    pub memory: MemoryPool<'a>,
    /// The GPU, or `None` for a machine without one.
    pub gpu: Option<MachineGpu<'a>>,
    /// Network traffic.
    pub network: NetworkSeries<'a>,
    /// Processes to list, or `None` when they were not measured.
    pub processes: Option<&'a [ProcessRow<'a>]>,
}

/// Build one machine's CPU, memory, GPU, network and process card.
///
/// From 60 columns by 12 rows the card shows graphs in two columns. Below that
/// it shows one row per reading, in the order CPU, memory, GPU, GPU memory,
/// network, cores, processes, and omits what doesn't fit.
///
/// A reading that is `None` or not finite shows `n/a`; a measured zero shows
/// `0`. A machine without a GPU has no GPU section. GPU memory that is
/// [`GpuMemory::Shared`] appears once, as the system pool.
///
/// The host collects the measurements and draws any border.
#[must_use]
pub fn machine_card(card: &MachineCard<'_>, width: usize, height: usize) -> WidgetOutput {
    let mut lines = vec![row(vec![Run::new(card.name, Tone::Accent)], width)];
    let body = height.saturating_sub(1);
    lines.extend(if width >= GRAPHS.0 && height >= GRAPHS.1 {
        graphs(card, width, body)
    } else {
        readings(card, width, body)
    });
    lines.truncate(height);
    WidgetOutput::new(lines)
}

fn graphs(card: &MachineCard<'_>, width: usize, height: usize) -> Vec<WidgetLine> {
    let left = (width - 1) * 3 / 5;
    let right = width - 1 - left;

    let cpu_rows = height - height / 3;
    let mut first = titled(
        cpu_title(card),
        busy_graph(card.cpu),
        left,
        cpu_rows,
        card.cores,
    );
    first.extend(network_graph(&card.network, left, height / 3));

    let mut sections = vec![(memory_title(card), pool_graph(card.memory))];
    if let Some(gpu) = card.gpu {
        sections.push((busy_title("GPU", gpu.busy), busy_graph(gpu.busy)));
        if let GpuMemory::Separate(pool) = gpu.memory {
            sections.push((pool_title("VRAM", pool, false), pool_graph(pool)));
        }
    }
    let count = sections.len() + 1;
    let mut second = Vec::with_capacity(height);
    for (index, (title, graph)) in sections.into_iter().enumerate() {
        let rows = height / count + usize::from(index < height % count);
        second.extend(titled(title, graph, right, rows, &[]));
    }
    second.extend(processes(card.processes, right, height - second.len()));

    first
        .into_iter()
        .zip(second)
        .map(|(mut left, right)| {
            left.runs.push(Run::new(" ", Tone::Plain));
            left.runs.extend(right.runs);
            left
        })
        .collect()
}

fn readings(card: &MachineCard<'_>, width: usize, height: usize) -> Vec<WidgetLine> {
    let mut lines = vec![
        busy_meter("CPU", card.cpu, width),
        pool_meter("MEM", card.memory, shares_memory(card), width),
    ];
    if let Some(gpu) = card.gpu {
        lines.push(busy_meter("GPU", gpu.busy, width));
        if let GpuMemory::Separate(pool) = gpu.memory {
            lines.push(pool_meter("VRAM", pool, false, width));
        }
    }
    lines.push(row(network_title(&card.network), width));
    lines.extend(core_grid(card.cores, width, card.cores.len().min(height)).lines);
    lines.resize_with(lines.len().min(height), WidgetLine::default);
    let rest = height - lines.len();
    lines.extend(processes(card.processes, width, rest));
    lines
}

/// A title over a graph, with any `cores` below it in at most half the space.
fn titled(
    title: Vec<Run>,
    (history, maximum): (&[f64], f64),
    width: usize,
    height: usize,
    cores: &[CoreSeries<'_>],
) -> Vec<WidgetLine> {
    let body = height.saturating_sub(1);
    let core_rows = cores.len().min(body / 2);
    let mut lines = vec![row(title, width)];
    lines.extend(
        sparkline(
            history,
            maximum,
            width,
            body - core_rows,
            SparkDirection::Up,
        )
        .lines,
    );
    lines.extend(core_grid(cores, width, core_rows).lines);
    lines.truncate(height);
    lines
}

fn network_graph(network: &NetworkSeries<'_>, width: usize, height: usize) -> Vec<WidgetLine> {
    let mut lines = vec![row(network_title(network), width)];
    lines.extend(
        butterfly_history(
            network.sent_history,
            network.received_history,
            network.maximum,
            width,
            height.saturating_sub(1),
        )
        .lines,
    );
    lines.truncate(height);
    lines
}

fn processes(rows: Option<&[ProcessRow<'_>]>, width: usize, height: usize) -> Vec<WidgetLine> {
    let note = match rows {
        None => MISSING,
        Some([]) => "none",
        Some(_) => "",
    };
    let mut lines = vec![row(title("PROCESSES", note, Tone::Muted), width)];
    for process in rows.unwrap_or_default() {
        let value: String = process.value.chars().take(width).collect();
        let name_width = width.saturating_sub(value.chars().count() + 1);
        lines.push(row(
            vec![
                Run::new(super::fit(process.name, name_width), Tone::Plain),
                Run::new(" ", Tone::Plain),
                Run::new(value, Tone::Healthy),
            ],
            width,
        ));
    }
    lines.resize_with(height, || row(Vec::new(), width));
    lines
}

fn measured(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

fn number(value: Option<f64>) -> String {
    measured(value).map_or_else(|| MISSING.to_owned(), |value| format!("{value:.0}"))
}

fn title(label: &str, value: &str, tone: Tone) -> Vec<Run> {
    vec![
        Run::new(label, Tone::Label),
        Run::new(" ", Tone::Plain),
        Run::new(value, tone),
    ]
}

fn busy_title(label: &str, busy: BusySeries<'_>) -> Vec<Run> {
    match measured(busy.current) {
        Some(value) => title(
            label,
            &format!("{value:.0}%"),
            tone_for_ratio(ratio(value, 100.0)),
        ),
        None => title(label, MISSING, Tone::Muted),
    }
}

fn cpu_title(card: &MachineCard<'_>) -> Vec<Run> {
    busy_title("CPU", card.cpu)
}

fn busy_graph(busy: BusySeries<'_>) -> (&[f64], f64) {
    (busy.history, 100.0)
}

fn shares_memory(card: &MachineCard<'_>) -> bool {
    matches!(card.gpu, Some(gpu) if matches!(gpu.memory, GpuMemory::Shared))
}

fn memory_title(card: &MachineCard<'_>) -> Vec<Run> {
    pool_title("MEM", card.memory, shares_memory(card))
}

fn pool_text(pool: MemoryPool<'_>, shared: bool) -> String {
    let amounts = match (measured(pool.used), measured(pool.capacity)) {
        (None, None) => MISSING.to_owned(),
        _ => format!(
            "{}/{} {}",
            number(pool.used),
            number(pool.capacity),
            pool.unit
        ),
    };
    if shared {
        format!("{amounts} CPU+GPU")
    } else {
        amounts
    }
}

/// The share of a pool in use, when both halves are known.
fn pool_level(pool: MemoryPool<'_>) -> Option<f64> {
    let capacity = measured(pool.capacity).filter(|capacity| *capacity > 0.0)?;
    Some(ratio(measured(pool.used)?, capacity))
}

fn pool_title(label: &str, pool: MemoryPool<'_>, shared: bool) -> Vec<Run> {
    let tone = pool_level(pool).map_or(Tone::Muted, tone_for_ratio);
    title(label, &pool_text(pool, shared), tone)
}

fn pool_graph(pool: MemoryPool<'_>) -> (&[f64], f64) {
    (pool.history, pool.capacity.unwrap_or(0.0))
}

fn network_title(network: &NetworkSeries<'_>) -> Vec<Run> {
    if measured(network.sent).is_none() && measured(network.received).is_none() {
        return title("NET", MISSING, Tone::Muted);
    }
    let text = format!(
        "sent {} received {} {}",
        number(network.sent),
        number(network.received),
        network.unit
    );
    title("NET", &text, Tone::Plain)
}

fn busy_meter(label: &str, busy: BusySeries<'_>, width: usize) -> WidgetLine {
    let value = measured(busy.current);
    meter(
        label,
        value.map(|value| ratio(value, 100.0)),
        &value.map_or_else(String::new, |value| format!("{value:.0}%")),
        width,
    )
}

fn pool_meter(label: &str, pool: MemoryPool<'_>, shared: bool, width: usize) -> WidgetLine {
    match pool_level(pool) {
        Some(level) => meter(label, Some(level), &pool_text(pool, shared), width),
        None => row(pool_title(label, pool, shared), width),
    }
}

fn meter(label: &str, level: Option<f64>, value: &str, width: usize) -> WidgetLine {
    level
        .and_then(|level| {
            heat_meter(label, level * 100.0, value, width, 1)
                .lines
                .pop()
        })
        .unwrap_or_else(|| row(title(label, MISSING, Tone::Muted), width))
}

fn row(runs: Vec<Run>, width: usize) -> WidgetLine {
    fitted_line(runs, width)
}
