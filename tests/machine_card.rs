use newtui::{
    machine_card, BusySeries, CoreSeries, GpuMemory, MachineCard, MachineGpu, MemoryPool,
    NetworkSeries, ProcessRow, WidgetOutput,
};

const SIZES: [(usize, usize); 2] = [(100, 24), (40, 12)];

fn busy(value: f64) -> BusySeries<'static> {
    BusySeries {
        current: Some(value),
        history: &[10.0, 40.0, 90.0],
    }
}

fn pool(used: f64) -> MemoryPool<'static> {
    MemoryPool {
        used: Some(used),
        capacity: Some(64.0),
        history: &[8.0, 16.0, 24.0],
        unit: "GB",
    }
}

fn full(gpu: Option<MachineGpu<'static>>) -> MachineCard<'static> {
    MachineCard {
        name: "builder",
        cpu: busy(45.0),
        cores: &[CoreSeries {
            label: "0",
            current: 45.0,
            history: &[20.0, 45.0],
            maximum: 100.0,
        }],
        memory: pool(24.0),
        gpu,
        network: NetworkSeries {
            sent: Some(3.0),
            received: Some(7.0),
            sent_history: &[1.0, 3.0],
            received_history: &[9.0, 7.0],
            maximum: 10.0,
            unit: "MB/s",
        },
        processes: Some(&[ProcessRow {
            name: "rustc",
            value: "31%",
        }]),
    }
}

fn gpu(memory: GpuMemory<'static>) -> Option<MachineGpu<'static>> {
    Some(MachineGpu {
        busy: busy(80.0),
        memory,
    })
}

fn text(output: &WidgetOutput) -> String {
    output
        .lines
        .iter()
        .map(|line| {
            let row: String = line.runs.iter().map(|run| run.text.as_str()).collect();
            row + "\n"
        })
        .collect()
}

fn render(card: &MachineCard<'_>, (width, height): (usize, usize)) -> String {
    let output = machine_card(card, width, height);
    output.validate(width, height).unwrap();
    text(&output)
}

#[test]
fn both_layouts_show_every_reading() {
    for size in SIZES {
        let card = render(&full(gpu(GpuMemory::Separate(pool(12.0)))), size);
        for expected in [
            "builder",
            "CPU",
            "45%",
            "MEM",
            "24/64 GB",
            "GPU",
            "80%",
            "VRAM",
            "12/64 GB",
            "sent 3 received 7 MB/s",
            "PROCESSES",
            "rustc",
            "31%",
        ] {
            assert!(
                card.contains(expected),
                "{size:?} lacks {expected}:\n{card}"
            );
        }
        assert!(!card.contains("n/a"), "{card}");
    }
}

// GUARD: machine_card_shows_a_missing_reading_differently_from_zero — this is a guard; tests/mutations.rs must show it red.
#[test]
fn machine_card_shows_a_missing_reading_differently_from_zero() {
    let card = |value: Option<f64>| MachineCard {
        cpu: BusySeries {
            current: value,
            history: &[],
        },
        memory: MemoryPool {
            used: value,
            capacity: value.map(|_| 64.0),
            unit: "GB",
            ..MemoryPool::default()
        },
        network: NetworkSeries {
            sent: value,
            received: value,
            unit: "MB/s",
            ..NetworkSeries::default()
        },
        processes: value.map(|_| &[][..]),
        ..MachineCard::default()
    };
    for size in SIZES {
        let zero = render(&card(Some(0.0)), size);
        assert!(!zero.contains("n/a"), "{zero}");
        for expected in ["0%", "0/64 GB", "sent 0 received 0", "none"] {
            assert!(
                zero.contains(expected),
                "{size:?} lacks {expected}:\n{zero}"
            );
        }
        for missing in [None, Some(f64::NAN), Some(f64::INFINITY)] {
            let mut input = card(missing);
            input.memory.capacity = None;
            input.processes = None;
            let shown = render(&input, size);
            assert_eq!(shown.matches("n/a").count(), 4, "{missing:?}:\n{shown}");
            assert!(!shown.contains('0'), "{missing:?}:\n{shown}");
        }
    }
}

// GUARD: machine_card_charts_a_shared_pool_exactly_once — this is a guard; tests/mutations.rs must show it red.
#[test]
fn machine_card_charts_a_shared_pool_exactly_once() {
    for size in SIZES {
        let shared = render(&full(gpu(GpuMemory::Shared)), size);
        assert_eq!(shared.matches("GB").count(), 1, "{shared}");
        assert!(shared.contains("24/64 GB CPU+GPU"), "{shared}");
        assert!(!shared.contains("VRAM"), "{shared}");

        let separate = render(&full(gpu(GpuMemory::Separate(pool(12.0)))), size);
        assert_eq!(separate.matches("GB").count(), 2, "{separate}");
        assert!(!separate.contains("CPU+GPU"), "{separate}");
    }
}

#[test]
fn a_gpu_that_was_not_measured_differs_from_no_gpu() {
    for size in SIZES {
        assert!(!render(&full(None), size).contains("GPU"));
        let unmeasured = Some(MachineGpu {
            busy: BusySeries::default(),
            memory: GpuMemory::Separate(MemoryPool::default()),
        });
        let card = render(&full(unmeasured), size);
        assert!(card.contains("GPU n/a"), "{card}");
        assert!(card.contains("VRAM n/a"), "{card}");
    }
}

#[test]
fn a_used_amount_without_a_capacity_is_shown_without_a_level() {
    let mut card = full(None);
    card.memory.capacity = None;
    for size in SIZES {
        let shown = render(&card, size);
        assert!(shown.contains("24/n/a GB"), "{shown}");
    }
}

#[test]
fn every_size_and_number_keeps_the_rectangle() {
    for value in [
        0.0,
        50.0,
        500.0,
        -5.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let history = [value; 3];
        let series = BusySeries {
            current: Some(value),
            history: &history,
        };
        let pool = MemoryPool {
            used: Some(value),
            capacity: Some(value),
            history: &history,
            unit: "日本",
        };
        let cores = [CoreSeries {
            label: "a long label",
            current: value,
            history: &history,
            maximum: value,
        }; 40];
        let rows = [ProcessRow {
            name: "a\nlong name",
            value: "a long measurement",
        }; 40];
        for memory in [GpuMemory::Separate(pool), GpuMemory::Shared] {
            let card = MachineCard {
                name: "日本語",
                cpu: series,
                cores: &cores,
                memory: pool,
                gpu: Some(MachineGpu {
                    busy: series,
                    memory,
                }),
                network: NetworkSeries {
                    sent: Some(value),
                    received: Some(value),
                    sent_history: &history,
                    received_history: &history,
                    maximum: value,
                    unit: "MB/s",
                },
                processes: Some(&rows),
            };
            for width in [0, 1, 2, 8, 59, 60, 61, 200] {
                for height in 0..30 {
                    machine_card(&card, width, height)
                        .validate(width, height)
                        .unwrap_or_else(|error| panic!("{value} {width}x{height}: {error}"));
                }
            }
        }
    }
}
