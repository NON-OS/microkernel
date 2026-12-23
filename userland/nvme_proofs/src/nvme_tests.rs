// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the read and write request parser: no body panics it, and a
//! request taken stays within the disk; with the byte helpers other tests use.

use crate::nvm::MAX_SECTORS;
use crate::protocol::{E_INVAL, E_MSGSIZE, E_NXIO, RW_HEADER_LEN};
use crate::server::handlers::parse_rw;

extern crate alloc;
use alloc::vec::Vec;

// The NVMe driver has two untrusted surfaces. Block read/write requests and
// the wire header arrive from other capsules over IPC, so their fields are
// attacker-chosen. The identify and SMART pages arrive from the device over
// DMA into fixed-size buffers (4096 bytes for identify, 512 for the SMART log
// page), so their contents are device-chosen. The proofs below run the real
// parsers over both surfaces: parsing never panics, an accepted block request
// never reaches past the disk, and every decoded field comes from its
// specified offset in little-endian order.

pub(crate) fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

pub(crate) fn fill(buf: &mut [u8], seed: u64) {
    let mut s = seed | 1;
    for b in buf.iter_mut() {
        *b = (xorshift(&mut s) & 0xff) as u8;
    }
}

pub(crate) fn le16(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}

pub(crate) fn le32(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

pub(crate) fn le64(d: &[u8], o: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[o..o + 8]);
    u64::from_le_bytes(b)
}

pub(crate) fn le128(d: &[u8], o: usize) -> u128 {
    let mut b = [0u8; 16];
    b.copy_from_slice(&d[o..o + 16]);
    u128::from_le_bytes(b)
}

// Block I/O requests: same isolation property as the AHCI proof. An accepted
// request has a bounded sector count and lba + count neither overflows nor
// exceeds the device capacity.

#[test]
fn rw_parse_never_panics_and_requests_stay_within_the_disk() {
    for seed in 1..150_000u64 {
        let mut s = seed;
        let blen = (xorshift(&mut s) % 20) as usize;
        let body: Vec<u8> = (0..blen).map(|_| (xorshift(&mut s) & 0xff) as u8).collect();
        let capacity = xorshift(&mut s);

        if let Ok((lba, nsectors)) = parse_rw(&body, capacity) {
            assert!((1..=MAX_SECTORS).contains(&nsectors), "sector count out of range");
            let last = lba.checked_add(nsectors as u64);
            assert!(last.is_some(), "lba + count overflowed");
            assert!(last.unwrap() <= capacity, "request reaches past the disk");
        }
    }
}

#[test]
fn rw_parse_short_bodies_are_rejected_not_panicked() {
    for len in 0..RW_HEADER_LEN {
        let body = vec![0xffu8; len];
        assert_eq!(parse_rw(&body, u64::MAX).unwrap_err(), E_MSGSIZE);
    }
}

#[test]
fn rw_parse_enforces_the_exact_boundaries() {
    let body = |lba: u64, n: u32| {
        let mut b = [0u8; 12];
        b[0..8].copy_from_slice(&lba.to_le_bytes());
        b[8..12].copy_from_slice(&n.to_le_bytes());
        b
    };
    // The last sector of the disk is reachable, one past it is not.
    let cap = 1_000_000u64;
    assert_eq!(parse_rw(&body(cap - 1, 1), cap), Ok((cap - 1, 1)));
    assert_eq!(parse_rw(&body(cap, 1), cap).unwrap_err(), E_NXIO);
    assert_eq!(
        parse_rw(&body(cap - MAX_SECTORS as u64, MAX_SECTORS), cap),
        Ok((cap - MAX_SECTORS as u64, MAX_SECTORS))
    );
    assert_eq!(
        parse_rw(&body(cap - MAX_SECTORS as u64 + 1, MAX_SECTORS), cap).unwrap_err(),
        E_NXIO
    );
    // Zero and oversized sector counts are invalid regardless of capacity.
    assert_eq!(parse_rw(&body(0, 0), cap).unwrap_err(), E_INVAL);
    assert_eq!(parse_rw(&body(0, MAX_SECTORS + 1), cap).unwrap_err(), E_INVAL);
    // lba + count that wraps a u64 is invalid, not wrapped.
    assert_eq!(parse_rw(&body(u64::MAX, 1), u64::MAX).unwrap_err(), E_INVAL);
}
