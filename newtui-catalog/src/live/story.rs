//! Scripted, local sources. A tick is one quarter second. No process or service
//! is involved in building, testing, submitting a prompt or deploying a host.
use newtui::components::accordion::Item;

pub const READY: usize = 25;
pub const CHECKED: usize = 32;
pub const TESTED: usize = 55;
pub const DONE: usize = 61;
pub const STARTUP: &[&str] = &[
    "Locating workspace root",
    "Opening orchard / gateway",
    "Loading project rules",
    "Reading workspace defaults",
    "Checking the working tree",
    "Preserving two local edits",
    "Resolving the main branch",
    "Opening the session index",
    "Reading tool declarations",
    "Checking workspace boundaries",
    "Reading the model profile",
    "Selecting the local simulator",
    "Connecting to tools",
    "Loading the file browser",
    "Loading the source index",
    "Warming the Rust parser",
    "Restoring symbol locations",
    "Indexing gateway routes",
    "Reading the build graph",
    "Checking test profiles",
    "Locating the Linux runner",
    "Locating the macOS runner",
    "Reading cached build logs",
    "Loading the failure report",
    "Indexing changed files",
    "Restoring the last selection",
    "Resolving terminal capabilities",
    "Measuring the history viewport",
    "Binding the plan view",
    "Registering editor actions",
    "Preparing the prompt",
    "Checking model availability",
    "Verifying read-only mode",
    "Attaching the event stream",
    "Starting the session clock",
    "Opening session",
];

pub const PROMPT: &str = "Compare the failed builds on Linux and macOS.
Find the first failing check on each runner.
Keep my local edits intact.
Use the logs from the last run on main.
Check whether the timeout changed in build.yml.
Compare the response time to the configured limit.
Separate the initial failure from retries.
Show which endpoint failed and the expected status.
Include the matching line from the build file.
Explain why only one runner retried.
Suggest the smallest change that would fix both.
Do not modify files or rerun the deployment.";

pub const DRAFT: &str = "Also check the release build";
pub const STEPS: [&str; 3] = [
    "Read the build configuration",
    "Compare runner logs",
    "Summarize the first failure",
];
pub const RESULTS: [(&str, &str, &str); 6] = [
    ("Image digest", "match", "12 ms"),
    ("Configuration", "valid", "19 ms"),
    ("GET /health", "200 OK", "38 ms"),
    ("GET /checkout", "503 timeout", "2,420 ms"),
    ("Retry 1", "503 timeout", "2,380 ms"),
    ("Traffic gate", "held", "0% routed"),
];

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub enum Kind {
    Job,
    Prompt,
    Answer,
    Table,
}

pub struct Entry {
    pub item: Item,
    pub kind: Kind,
    pub body: String,
}

impl Entry {
    fn job(id: &str, title: &str, status: &str, active: bool, body: String) -> Self {
        let n = body.lines().count();
        Self {
            item: Item::new(id, title, status).active(active).detail(id, n),
            kind: Kind::Job,
            body,
        }
    }
    fn text(id: String, kind: Kind, body: String) -> Self {
        Self {
            item: Item::new(&id, "", "").detail(&id, body.lines().count()),
            kind,
            body,
        }
    }
}

fn startup(t: usize) -> Entry {
    let count = (2 + t * 2).min(STARTUP.len());
    let active = t < READY;
    Entry::job(
        "startup",
        if active {
            "Starting session"
        } else {
            "Session ready"
        },
        &format!("{count} lines"),
        active,
        STARTUP[..count].join("\n"),
    )
}

fn runners(t: usize) -> Entry {
    let mut log = vec!["Loading archived job logs for main".to_owned()];
    let checks = [
        "auth",
        "inventory",
        "cart",
        "pricing",
        "tax",
        "shipping",
        "checkout",
    ];
    for i in 0..t.min(TESTED) {
        let os = if i % 2 == 0 { "linux" } else { "macOS" };
        let group = checks[i / 8];
        let result = match i {
            48 => "503 after 2,420 ms",
            49 => "503 after 2,380 ms",
            50 => "retry 1   503 after 2,401 ms",
            51 => "retries disabled",
            52 => "41 passed, 1 failed",
            53 => "41 passed, 1 failed",
            54 => "first failure matched",
            _ => "200 OK",
        };
        log.push(format!("{os:<7}  {:02}   /{group:<12} {result}", i / 2 + 1));
    }
    let active = t < TESTED;
    let status = if active {
        format!("{} / 55 lines", t)
    } else {
        "2 failures".into()
    };
    Entry::job(
        "tests",
        "Compare runner logs",
        &status,
        active,
        log.join("\n"),
    )
}

fn config(t: usize) -> Entry {
    let lines = [
        "Opening .github/workflows/build.yml",
        "Reading the test matrix",
        "Linux and macOS share one service profile",
        "Comparing against the last green build",
        "  38    service: checkout",
        "  39    expect_status: 200",
        "- 40    timeout_ms: 3000",
        "+ 40    timeout_ms: 2000",
        "  41    retry_linux: 1",
        "  42    retry_macos: 0",
        "The deadline dropped by one second.",
    ];
    let active = t < CHECKED;
    Entry::job(
        "config",
        "Read build.yml",
        if active { "reading" } else { "line 40 changed" },
        active,
        lines[..(1 + (t - 9) / 2).min(lines.len())].join("\n"),
    )
}

pub fn events(t: usize, prompts: &[String], elapsed: Option<usize>) -> Vec<Entry> {
    let mut entries = vec![startup(t)];
    for (index, text) in prompts.iter().enumerate() {
        entries.push(Entry::text(
            format!("prompt-{index}"),
            Kind::Prompt,
            text.clone(),
        ));
        if index != 0 {
            continue;
        }
        if let Some(n) = elapsed {
            entries.push(runners(n));
            if n >= 9 {
                entries.push(config(n));
            }
            if n >= DONE {
                entries.push(Entry::text("answer".into(),Kind::Answer,
                    "Both runners first failed on GET /checkout. They expected 200 and received 503.\nLinux waited 2,420 ms and retried once. macOS waited 2,380 ms without a retry.\nbuild.yml line 40 lowered the timeout to 2,000 ms. Restore 3,000 ms and rerun both.\nYour two local edits are untouched.".into()));
            }
        }
    }
    entries
}

pub fn progress(elapsed: Option<usize>) -> usize {
    let n = elapsed.unwrap_or_default();
    [CHECKED, TESTED, DONE]
        .iter()
        .filter(|&&at| n >= at)
        .count()
}

pub fn hosts(t: usize, filter: &str) -> Vec<Entry> {
    let mut failed = Entry::job(
        "ams",
        "ams-02    Amsterdam",
        "checkout failed",
        false,
        String::new(),
    );
    failed.kind = Kind::Table;
    failed.item = failed.item.child("results", RESULTS.len());
    let ready = |id: &str, title: &str| {
        Entry::job(
            id,
            title,
            "healthy",
            false,
            "Drained connections\nInstalled gateway 2.8.4\nHealth check passed\nTraffic restored"
                .into(),
        )
    };
    let mut entries = vec![
        ready("sea", "sea-01    Seattle"),
        ready("yul", "yul-01    Montreal"),
        failed,
        ready("fra", "fra-01    Frankfurt"),
        ready("sin", "sin-01    Singapore"),
        ready("syd", "syd-01    Sydney"),
    ];
    let log = (0..=(t + 3).min(63))
        .rev()
        .map(|ago| {
            let sample = t + 4 - ago;
            format!(
                "GET /health  200  {:>2} ms  {:>3}% live",
                31 + (sample * 17) % 29,
                (5 + sample / 2).min(100)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    entries.push(Entry::job(
        "iad",
        "iad-03    Virginia",
        &format!("sampling   {} probes", t + 4),
        true,
        log,
    ));
    let needle = filter.to_lowercase();
    entries.retain(|e| {
        format!("{} {}", e.item.summary, e.item.status)
            .to_lowercase()
            .contains(&needle)
    });
    entries
}
