// NONOS Operating System (AGPL-3.0-or-later)
//! A production or release kernel refuses an image ceiling that is absent,
//! short or zero (NKA-2026-023); a development build keeps the unrestricted
//! default for an absent file.

use crate::ceiling::ceiling_refusal;
use std::path::Path;

const COMMITTED: &str = "../../nonos-data/trust/policy/image_capability_ceiling.bin";

#[test]
fn a_strict_build_refuses_an_absent_ceiling() {
    let why = ceiling_refusal(true, None).expect("no file in a strict build");
    assert!(why.contains("image_capability_ceiling.bin"), "{why}");
}

#[test]
fn a_strict_build_refuses_a_ceiling_of_any_other_length() {
    for len in [0usize, 1, 4, 7, 9, 16] {
        let bytes = vec![0xffu8; len];
        let why = ceiling_refusal(true, Some(&bytes)).expect("wrong length in a strict build");
        assert!(why.contains(&format!("{len} bytes")), "{why}");
    }
}

#[test]
fn a_strict_build_refuses_a_zero_ceiling() {
    let why = ceiling_refusal(true, Some(&[0u8; 8])).expect("zero in a strict build");
    assert!(why.contains("zero"), "{why}");
}

#[test]
fn a_strict_build_takes_any_non_zero_eight_byte_ceiling() {
    assert_eq!(ceiling_refusal(true, Some(&1u64.to_le_bytes())), None);
    assert_eq!(ceiling_refusal(true, Some(&(1u64 << 63).to_le_bytes())), None);
    assert_eq!(ceiling_refusal(true, Some(&u64::MAX.to_le_bytes())), None);
}

#[test]
fn a_development_build_refuses_nothing() {
    assert_eq!(ceiling_refusal(false, None), None);
    assert_eq!(ceiling_refusal(false, Some(&[0u8; 8])), None);
    assert_eq!(ceiling_refusal(false, Some(&[1u8; 3])), None);
}

#[test]
fn the_committed_ceiling_builds_strict() {
    // The tree's own file is what a release build stages; it must pass.
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(COMMITTED))
        .expect("the committed ceiling file");
    assert_eq!(ceiling_refusal(true, Some(&bytes)), None);
}
