// NONOS Operating System (AGPL-3.0-or-later)
//! The receive descriptor is written by the chip, so its group flags, its
//! header pad and the buffer's length are all hostile. Over seeded buffers,
//! a third of them with every refusal bit clear, the parse never panics,
//! and a frame it accepts starts past the six fixed words, is at least ten
//! bytes long and ends exactly at the buffer's end; a frame whose group
//! flags reach past the buffer is refused.

use crate::mac::rxd::parse;

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]])
}

/// The words the groups the second word announces take, and the pad, as
/// the descriptor's own bits say: the frame cannot start before them.
fn least_start(d1: u32, d2: u32) -> usize {
    let groups = [(14, 4), (11, 4), (12, 2), (13, 2)];
    let mut w = 6 + groups.iter().filter(|(b, _)| d1 >> b & 1 != 0).map(|(_, n)| n).sum::<usize>();
    if d1 >> 13 & 1 != 0 && d1 >> 15 & 1 != 0 {
        w += 18;
    }
    4 * w + 2 * (d2 >> 14 & 3) as usize
}

#[test]
fn a_frame_comes_out_only_past_its_groups_and_ending_at_the_buffer_end() {
    let mut accepted = 0;
    for seed in 1..200_000u64 {
        let mut s = seed;
        let len = (xorshift(&mut s) % 220) as usize;
        let mut b: Vec<u8> = (0..len).map(|_| xorshift(&mut s) as u8).collect();
        if len >= 12 && seed % 3 == 0 {
            // Clear every refusal bit, so the walk over the groups is reached.
            let d1 = le32(&b, 1) & !(0xf << 25);
            let d2 = le32(&b, 2) & !(1 << 13 | 1 << 23 | 1 << 24);
            b[4..8].copy_from_slice(&d1.to_le_bytes());
            b[8..12].copy_from_slice(&d2.to_le_bytes());
        }
        let antennas = xorshift(&mut s) as u8;
        let Some(f) = parse(&b, antennas) else { continue };
        let (d1, d2) = (le32(&b, 1), le32(&b, 2));
        assert_eq!(f.start, least_start(d1, d2), "seed {seed}: the frame starts past its groups");
        assert!(f.start >= 24 && f.len >= 10, "seed {seed}: {f:?}");
        assert_eq!(f.start + f.len, b.len(), "seed {seed}: the frame ends at the buffer's end");
        accepted += 1;
    }
    assert!(accepted > 1000, "the shaped buffers reach the walk: {accepted}");
}
