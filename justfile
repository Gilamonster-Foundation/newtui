# justfile for newtui.
#
# `just check` is the full local gate and mirrors .github/workflows/ci.yml.
# Keep the three in step: this file, that workflow, and .githooks/pre-push.
#
# The FORMAL layer (spec/tla/, formal/) mirrors .github/workflows/formal.yml.
# It splits on toolchain cost, and the split is written down in all three
# places — here, the hook header, and that workflow's header:
#
#   `no-sorry` and `model` are in `check` and in the push hook. Both are
#   cheap — a grep and a cargo run — and there is no excuse for a
#   milliseconds-long gate being CI-only.
#
#   `lean`, `lean-mutations`, `tla` and `mutations` are NOT in `check`. They
#   need a Lean toolchain and a pinned 10 MB tla2tools.jar, and requiring both
#   in every developer's pre-push would be disproportionate. They are CI-only
#   BY DESIGN, the way newt-agent's formal.yml records `HOOK PARITY:
#   intentionally NONE`. Run them locally with `just formal`.

# Format, lint, test and document — the whole gate.
check: fmt clippy test doc leaf coverage catalog-check catalog-coverage markdown-check corpus-check corpus-coverage corpus-consumers binding binding-coverage python-coverage capture-check rust-mutations no-sorry model

# Verify formatting (does not modify files).
fmt:
    cargo fmt --all -- --check

# Lint at every feature setting that ships. `--no-default-features` is the
# configuration a headless consumer actually gets, so it is linted too.
clippy:
    cargo clippy --all-targets --all-features -- -D warnings
    cargo clippy --all-targets --no-default-features -- -D warnings

# Test in both configurations. Plain `cargo test` includes doctests, which
# `--all-targets` skips — and the README's examples are doctests.
test:
    cargo test --all-features
    cargo test --no-default-features

# Docs must build clean: a broken intra-doc link in a crate whose whole job is
# explaining a seam is a defect in the product, not in the docs.
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

# The leaf invariant — the runtime closure stays empty. See tests/leaf.rs.
leaf:
    cargo test --test leaf

# The coverage floor. IN `check`, and so in the push hook, because the
# instrumented build takes 13 seconds on this crate — the "disproportionate in
# every developer's pre-push" argument the hook header makes about Lean and a
# JVM does not reach this far, and a floor nobody runs locally is a floor that
# is discovered in CI.
#
# 80% is a FLOOR, not a target. main sits near 94% and CRAFT-08 asks for
# near-total on the production view; the gate exists to catch a cliff, not to
# bless the fourteen points between. --all-features and not both settings:
# the ratatui path is strictly more code, and instrumenting the crate twice to
# re-measure the same core would double the cost of the gate for nothing.
coverage:
    cargo llvm-cov --all-features --summary-only --fail-under-lines 80

# The live catalogue is deliberately not a default member. Name it in every
# gate so its display and input behavior cannot disappear behind that boundary.
catalog-check:
    cargo clippy -p newtui-catalog --all-targets -- -D warnings
    cargo test -p newtui-catalog
    RUSTDOCFLAGS="-D warnings" cargo doc -p newtui-catalog --no-deps

catalog-coverage:
    cargo llvm-cov -p newtui-catalog --summary-only --fail-under-lines 80

# Both the body adapter and its temporary renderer port are non-default.
markdown-check:
    cargo clippy -p newtui-markdown -p scrybe-ratatui --all-targets -- -D warnings
    cargo test -p newtui-markdown -p scrybe-ratatui
    cargo test -p newtui-markdown --example doc_tabs
    RUSTDOCFLAGS="-D warnings" cargo doc -p newtui-markdown -p scrybe-ratatui --no-deps
    cargo llvm-cov -p newtui-markdown -p scrybe-ratatui --summary-only --fail-under-lines 80

# Portable evidence and native consumers are optional products, explicitly gated.
corpus-check:
    cargo clippy -p newtui-corpus --all-targets -- -D warnings
    cargo test -p newtui-corpus
    RUSTDOCFLAGS="-D warnings" cargo doc -p newtui-corpus --no-deps

corpus-coverage:
    cargo llvm-cov -p newtui-corpus --summary-only --fail-under-lines 80

corpus-consumers:
    scripts/check-corpus-consumers.sh

# Optional host for exploring the actual library; no installation required.
catalog *args:
    cargo run -p newtui-catalog -- {{args}}

# Three independent editors beside a live session. F12 toggles the form.
editor:
    cargo run --locked -p newtui-catalog -- --item editor --editor vi --bind fields=F12

# Review a change over the screen or in an accordion. No files are written.
[positional-arguments]
dialog *args:
    cargo run --locked -p newtui-catalog --example dialog -- "$@"

# Record reproducible screenshots and behavior from the real terminal host.
catalog-capture:
    scripts/capture-catalog.sh

# Recorder boundary checks use fake tools; real VHS remains an optional workflow.
capture-check:
    python3 -m unittest discover -s scripts -p 'test_*.py'

# PyO3 remains outside the default members, so each binding command names its
# package. That explicitness is what keeps a plain core build leaf-only.
binding:
    cargo clippy -p newtui-py --all-targets -- -D warnings
    cargo test -p newtui-py
    RUSTDOCFLAGS="-D warnings" cargo doc -p newtui-py --no-deps

# Rust coverage for the binding adapter itself. Python drives the same surface
# below, but only the embedded-interpreter tests make LLVM see through PyO3.
binding-coverage:
    cargo llvm-cov -p newtui-py --summary-only --fail-under-lines 80 --ignore-filename-regex 'newtui-py/tests/'

# Build the extension into the selected Python environment, execute both API
# directions and every Python documentation fence, then enforce Python's own
# source-line floor. Set PYTHON to select an interpreter explicitly.
python-coverage:
    scripts/check-python.sh

# Every Rust guard has a defect it provably catches. Named target because
# tests/mutations.rs is `test = false` — it builds a mutated copy of the crate
# per row, so it must not run inside every ordinary `cargo test`.
#
# NAMED `rust-mutations`, not `mutations`, and the reason is a near miss worth
# recording: this recipe and the TLA+ one below were both called `mutations` on
# two branches that had to merge. `just` would have taken one definition and
# the other suite would have vanished from `check` in silence — a whole
# assurance layer deleted by a name collision, which is the exact failure mode
# both suites exist to catch.
rust-mutations:
    cargo test --test mutations -- --nocapture

# --- the formal layer -------------------------------------------------------

# The text half of the proof gate: no `sorry`, no `native_decide`, no `axiom`
# declaration, and every theorem inside the `#print axioms` audit. `lake build`
# exits 0 on all four, so this grep is the only thing between them and a green
# badge. Pure text, milliseconds, no toolchain — which is why it is in `check`
# and in the push hook.
no-sorry:
    scripts/check-lean-proofs.sh

# The bridge. Regenerates spec/tla/lib/RustObs.tla from a real `Explorer::explore`
# run and fails on drift. Needs cargo and nothing else, so it is in `check`:
# a change to src/explore.rs that moves a report counter must not reach CI
# before the model has been asked to agree with it.
model:
    scripts/check-model.sh

# Rewrite spec/tla/lib/RustObs.tla after a deliberate change to the explorer. EXPECT
# TLC to go red on ModelMatchesRust afterwards until the model agrees — that red
# is the point of the gate.
regen-model:
    scripts/check-model.sh --write

# Machine-check every theorem (needs a Lean toolchain; see formal/README.md).
lean:
    cd formal && lake build

# Every proof gate gets a mutation that turns it red, EXECUTED — including the
# one only `#guard_msgs` can catch, where a theorem picks up `Classical.choice`
# from core and no grep can see it. Needs the Lean toolchain.
lean-mutations:
    scripts/check-lean-mutations.sh

# Model-check every green configuration (needs java; check.sh fetches the
# pinned, checksum-verified tla2tools.jar).
tla:
    spec/tla/check.sh
    spec/tla/test-check.sh

# Run every TLA+ mutation and assert the verdict it declares. An invariant with
# no mutation that turns it red is decoration.
tla-mutations:
    scripts/check-mutations.sh

# Everything in the formal layer. Not part of `check` — see the header.
formal: no-sorry lean lean-mutations tla tla-mutations model

# Regenerate both animated formats from each tape (needs `vhs` and `ffmpeg`).
demos:
    bash scripts/capture-demos.sh

# Regenerate both formats for one demo.
demo name:
    bash scripts/capture-demos.sh {{quote(name)}}
