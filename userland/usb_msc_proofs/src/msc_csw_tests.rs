// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the command status wrapper and the probe encoding: only the
//! exact CSW shape is taken, and a probe writes the bindings parsed.

// The probe encoding of the bindings parsed, and the 13-byte command status
// wrapper, accepted only in its exact shape whatever bytes the device sends.

extern crate alloc;

use crate::bot;
use crate::descriptors::{encode_probe, parse_config};
use crate::protocol::{E_INVAL, E_PHASE, MAX_BINDINGS};
use crate::tests::msc_tests::{msc_config, xorshift};
use alloc::vec::Vec;

#[test]
fn encode_probe_writes_exactly_the_bindings_it_parsed() {
    let raw = msc_config(None);
    let result = parse_config(&raw).expect("a well-formed MSC configuration parses");
    let mut out = [0u8; 4 + 8 * MAX_BINDINGS];
    let n = encode_probe(&result, &mut out);
    assert_eq!(n, 4 + 8 * result.count);
    assert_eq!(u32::from_le_bytes([out[0], out[1], out[2], out[3]]), result.count as u32);
    assert_eq!(out[4], 3);
    assert_eq!(out[5], 0x81);
    assert_eq!(out[6], 0x02);
    assert_eq!(u16::from_le_bytes([out[8], out[9]]), 512);
    assert_eq!(u16::from_le_bytes([out[10], out[11]]), 512);
}

// Command status wrapper: 13 device-controlled bytes ending every transfer.

#[test]
fn csw_parse_accepts_only_the_exact_shape() {
    let mut csw = [0u8; 13];
    csw[0..4].copy_from_slice(&0x5342_5355u32.to_le_bytes());
    csw[4..8].copy_from_slice(&0xdead_beefu32.to_le_bytes());
    csw[8..12].copy_from_slice(&64u32.to_le_bytes());
    csw[12] = 1;
    let parsed = bot::parse(&csw).expect("a well-formed CSW parses");
    assert_eq!(parsed.tag, 0xdead_beef);
    assert_eq!(parsed.residue, 64);
    assert_eq!(parsed.status, 1);

    for len in (0..13).chain(14..20) {
        assert_eq!(bot::parse(&vec![0u8; len]).err(), Some(E_INVAL), "length {len}");
    }
    let mut bad_sig = csw;
    bad_sig[0] ^= 1;
    assert_eq!(bot::parse(&bad_sig).err(), Some(E_INVAL));
    for status in 3..=255u8 {
        let mut bad_status = csw;
        bad_status[12] = status;
        assert_eq!(bot::parse(&bad_status).err(), Some(E_PHASE));
    }
}

#[test]
fn csw_parse_never_panics_on_hostile_bytes() {
    for seed in 1..100_000u64 {
        let mut s = seed;
        let blen = (xorshift(&mut s) % 20) as usize;
        let raw: Vec<u8> = (0..blen).map(|_| (xorshift(&mut s) & 0xff) as u8).collect();
        if let Ok(parsed) = bot::parse(&raw) {
            assert_eq!(raw.len(), 13);
            assert!(parsed.status <= 2);
        }
    }
}
