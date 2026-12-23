// The NOX STARK decoder alone: counts, nested paths and field element
// canonicality, all attacker controlled. What it accepts must encode back to
// the same bytes, so no two inputs decode to one proof.
#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_stark::nox_stark::{decode, encode};

fuzz_target!(|data: &[u8]| {
    if let Some(p) = decode(data) {
        assert_eq!(encode(&p), data);
    }
});
