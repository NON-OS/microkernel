// NONOS Operating System (AGPL-3.0-or-later)
use crate::constants::dma::{RX_BUF_BYTES, RX_BUF_DATA_BYTES};
use crate::constants::MAX_ETHERNET_FRAME;
use crate::ring::{copy, u16_at, u8_at};

extern crate alloc;
use alloc::boxed::Box;

// The device fills a 32 KiB byte ring with per-packet records: a status
// word, a raw length, then the frame. RCR.WRAP is set, so a record that
// crosses the end of the ring is written on past it into the slack the
// allocation carries (RX_BUF_BYTES), not back at the start, and the driver
// reads linearly. The primitives below are the only way the walk touches
// memory, so their property is the isolation property: no read leaves the
// allocation for any offset, the u16 assembly is little-endian across the
// seam, and the copy fills exactly the caller buffer and nothing beyond it.

fn pattern(i: usize) -> u8 {
    (i % 251) as u8
}

fn ring_buf() -> Box<[u8; RX_BUF_BYTES]> {
    let mut b = Box::new([0u8; RX_BUF_BYTES]);
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = pattern(i);
    }
    b
}

fn expected(off: usize) -> u8 {
    if off < RX_BUF_BYTES {
        pattern(off)
    } else {
        0
    }
}

pub(super) fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn no_read_leaves_the_allocation() {
    let buf = ring_buf();
    let base = buf.as_ptr() as u64;
    let edges = [
        0usize,
        1,
        RX_BUF_DATA_BYTES - 1,
        RX_BUF_DATA_BYTES,
        RX_BUF_DATA_BYTES + 1,
        RX_BUF_BYTES - 1,
        RX_BUF_BYTES,
        RX_BUF_BYTES + 1,
        7 * RX_BUF_DATA_BYTES + 13,
        usize::MAX / 2,
        usize::MAX - 1,
    ];
    for &off in &edges {
        assert_eq!(u8_at(base, off), expected(off), "offset {off}");
    }
    let mut s = 1u64;
    for _ in 0..200_000 {
        let off = xorshift(&mut s) as usize % (2 * RX_BUF_BYTES);
        assert_eq!(u8_at(base, off), expected(off), "offset {off}");
    }
}

#[test]
fn u16_reads_assemble_little_endian_and_run_on_past_the_seam() {
    let buf = ring_buf();
    let base = buf.as_ptr() as u64;
    assert_eq!(u16_at(base, 0), u16::from_le_bytes([pattern(0), pattern(1)]));
    // With WRAP set the byte after the last one of the ring is in the slack, where
    // the device wrote it, not at the start of the ring.
    let seam = RX_BUF_DATA_BYTES - 1;
    assert_eq!(u16_at(base, seam), u16::from_le_bytes([pattern(seam), pattern(seam + 1)]));
    // The last byte of the allocation pairs with nothing past it.
    let last = RX_BUF_BYTES - 1;
    assert_eq!(u16_at(base, last), u16::from_le_bytes([pattern(last), 0]));
}

#[test]
fn a_frame_crossing_the_seam_is_read_from_the_slack() {
    let buf = ring_buf();
    let base = buf.as_ptr() as u64;
    // A frame that starts near the end of the ring and runs past it.
    let start = RX_BUF_DATA_BYTES - 5;
    let mut out = [0u8; 64];
    let n = out.len();
    copy(base, start, &mut out, n);
    for (i, b) in out.iter().enumerate() {
        assert_eq!(*b, pattern(start + i), "byte {i}");
    }
}

#[test]
fn an_oversized_length_never_writes_past_the_caller_buffer() {
    let buf = ring_buf();
    let base = buf.as_ptr() as u64;
    // A hostile raw length far beyond the output buffer: the copy must fill
    // exactly the buffer and stop, with the guard bytes untouched.
    let mut guarded = [0xEEu8; 96];
    let out_len = 32;
    copy(base, 7, &mut guarded[..out_len], usize::MAX / 2);
    for (i, b) in guarded.iter().enumerate().take(out_len) {
        assert_eq!(*b, pattern(7 + i), "byte {i}");
    }
    for b in guarded.iter().skip(out_len) {
        assert_eq!(*b, 0xEE, "the copy must never write past the caller's slice");
    }
}

// The frame gate constants fit the ring and the reply, checked when the tests build.
// read_frame rejects raw_len <= 4 and frame lengths above the Ethernet
// maximum or the buffer of the caller, so a copy is at most a full frame and
// always shorter than the ring.
const _: () = assert!(MAX_ETHERNET_FRAME + 4 < RX_BUF_DATA_BYTES);
