#![no_main]
//! Decoders never panic, and whatever they accept survives a round trip.
//!
//! Seed it, or random bytes only reach the rejection paths:
//! `cargo +nightly fuzz run corpus fuzz/corpus/corpus newtui-corpus/fixtures`
use libfuzzer_sys::fuzz_target;
use newtui_corpus::model::{Artifact, Corpus};

fuzz_target!(|bytes: &[u8]| {
    let _ = Corpus::from_canonical_bytes(bytes);
    if let Ok(artifact) = Artifact::from_json(bytes) {
        // Re-encoding may exceed the size cap, which is a legal error.
        if let Ok(json) = artifact.to_json() {
            let again = Artifact::from_json(&json).expect("own output must decode");
            assert_eq!(again.to_json().unwrap(), json);
        }
        let canonical = artifact.canonical_bytes().unwrap();
        Corpus::from_canonical_bytes(&canonical).expect("canonical bytes must decode");
    }
});
