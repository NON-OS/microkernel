// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the configuration descriptor reader: what binds, what does not,
//! and that hostile configurations are refused, with the helpers other
//! tests use.

use crate::descriptors::parse_config;
use crate::protocol::{E_INVAL, E_NO_MSC, MAX_BINDINGS};

extern crate alloc;

use alloc::vec::Vec;

// The mass-storage driver parses three untrusted surfaces. The configuration
// descriptor and the 13-byte command status wrapper come from the device, so
// every byte is chosen by potentially hostile hardware. The wire header and
// the block-request body come from other capsules over IPC. The proofs below
// run the real parsers over all three: parsing never panics, the descriptor
// walk terminates and never yields more bindings than its cap, a status
// wrapper is accepted only in its exact shape, and a block request is bounded
// before it ever becomes a SCSI command.

pub(crate) fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

// Configuration descriptor walk: device-controlled record stream.

pub(crate) fn msc_config(total_override: Option<u16>) -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(&[9, 0x02, 0, 0, 1, 1, 0, 0x80, 50]);
    raw.extend_from_slice(&[9, 0x04, 3, 0, 2, 0x08, 0x06, 0x50, 0]);
    raw.extend_from_slice(&[7, 0x05, 0x81, 0x02, 0x00, 0x02, 0]);
    raw.extend_from_slice(&[7, 0x05, 0x02, 0x02, 0x00, 0x02, 0]);
    let total = total_override.unwrap_or(raw.len() as u16);
    raw[2..4].copy_from_slice(&total.to_le_bytes());
    raw
}

#[test]
fn a_bulk_only_scsi_configuration_yields_one_binding() {
    let raw = msc_config(None);
    let result = parse_config(&raw).expect("a well-formed MSC configuration parses");
    assert_eq!(result.count, 1);
    let b = result.bindings[0];
    assert_eq!(b.interface, 3);
    assert_eq!(b.bulk_in, 0x81);
    assert_eq!(b.bulk_out, 0x02);
    assert_eq!(b.max_packet_in, 512);
    assert_eq!(b.max_packet_out, 512);
}

#[test]
fn non_msc_interfaces_and_non_bulk_endpoints_yield_no_binding() {
    let mut raw = msc_config(None);
    raw[9 + 5] = 0x03; // interface class HID instead of mass storage
    assert_eq!(parse_config(&raw).err(), Some(E_NO_MSC));

    let mut raw = msc_config(None);
    raw[18 + 3] = 0x03; // IN endpoint attribute interrupt instead of bulk
    assert_eq!(parse_config(&raw).err(), Some(E_NO_MSC));
}

#[test]
fn malformed_configurations_are_rejected_not_looped() {
    // Too short, wrong descriptor type, absurd totals.
    assert_eq!(parse_config(&[]).err(), Some(E_INVAL));
    assert_eq!(parse_config(&[9, 0x04, 9, 0, 0, 0, 0, 0, 0]).err(), Some(E_INVAL));
    let raw = msc_config(Some(8));
    assert_eq!(parse_config(&raw).err(), Some(E_INVAL));
    let raw = msc_config(Some(4096));
    assert_eq!(parse_config(&raw).err(), Some(E_INVAL));

    // A zero-length record must be an error, not an infinite loop.
    let mut raw = msc_config(None);
    raw[9] = 0;
    assert_eq!(parse_config(&raw).err(), Some(E_INVAL));

    // A record running past the declared total is an error.
    let mut raw = msc_config(None);
    raw[9] = 60;
    assert_eq!(parse_config(&raw).err(), Some(E_INVAL));
}

#[test]
fn the_binding_count_never_exceeds_its_cap() {
    let mut raw = Vec::new();
    raw.extend_from_slice(&[9, 0x02, 0, 0, 1, 1, 0, 0x80, 50]);
    for i in 0..(MAX_BINDINGS + 4) as u8 {
        raw.extend_from_slice(&[9, 0x04, i, 0, 2, 0x08, 0x06, 0x50, 0]);
        raw.extend_from_slice(&[7, 0x05, 0x81, 0x02, 0x00, 0x02, 0]);
        raw.extend_from_slice(&[7, 0x05, 0x02, 0x02, 0x00, 0x02, 0]);
    }
    let total = raw.len() as u16;
    raw[2..4].copy_from_slice(&total.to_le_bytes());
    let result = parse_config(&raw).expect("a flood of interfaces still parses");
    assert_eq!(result.count, MAX_BINDINGS);
}

#[test]
fn config_parse_never_panics_and_bindings_are_directional() {
    for seed in 1..150_000u64 {
        let mut s = seed;
        let blen = (xorshift(&mut s) % 600) as usize;
        let mut raw: Vec<u8> = (0..blen).map(|_| (xorshift(&mut s) & 0xff) as u8).collect();
        // Half the runs get a plausible prefix so the walk itself is exercised.
        if raw.len() >= 9 && seed % 2 == 0 {
            raw[1] = 0x02;
            let total = (raw.len() as u16).min(xorshift(&mut s) as u16);
            raw[2..4].copy_from_slice(&total.to_le_bytes());
        }
        if let Ok(result) = parse_config(&raw) {
            assert!(result.count >= 1 && result.count <= MAX_BINDINGS);
            for b in result.bindings.iter().take(result.count) {
                assert_ne!(b.bulk_in & 0x80, 0, "an IN endpoint must have the IN direction bit");
                assert_eq!(b.bulk_out & 0x80, 0, "an OUT endpoint must not have the IN bit");
                assert_ne!(b.bulk_out, 0, "a binding is complete only with a real OUT endpoint");
            }
        }
    }
}
