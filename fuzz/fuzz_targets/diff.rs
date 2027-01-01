#![no_main]
//! Any UTF-8 either parses or returns a typed error. It never panics.
use libfuzzer_sys::fuzz_target;

fuzz_target!(|source: &str| {
    let _ = newtui::diff::from_unified(source);
});
