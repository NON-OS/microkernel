// NONOS Operating System (AGPL-3.0-or-later)
//! The header of the boot area as the kernel writes it (slots.rs reads it): a
//! header encoded with its own hash, the recorded floor raised once a
//! kernel has come up, and which copy a new header goes to. The stage reads
//! only, and does not carry this file; the kernel mounts it beside
//! slots.rs, as the host proofs do.

use super::slots::{Header, State, FLOOR_AT, HASHED, HEADER_LEN, HEADER_SPAN, MAGIC, SLOT_AT, SLOT_LEN};

/// The header `h` would become once a kernel at `index` has come up: the
/// floor raised to `index` and the sequence moved on; None when the floor
/// is already there or above, or the sequence cannot move.
pub fn raised(h: &Header, index: u64) -> Option<Header> {
    let sequence = h.sequence.checked_add(1)?;
    (index > h.floor).then_some(Header { sequence, floor: index, ..*h })
}

/// Where in the area the header with `sequence` is written: copies
/// alternate, so the one being replaced is never the one being read.
pub fn write_at(sequence: u64) -> u64 {
    (sequence % 2) * HEADER_SPAN
}

/// `h` as one header copy, its hash over the rest: what `header` reads.
pub fn encode(h: &Header) -> [u8; HEADER_LEN] {
    let mut b = [0u8; HEADER_LEN];
    b[..8].copy_from_slice(&MAGIC);
    b[8..16].copy_from_slice(&h.sequence.to_le_bytes());
    b[FLOOR_AT..FLOOR_AT + 8].copy_from_slice(&h.floor.to_le_bytes());
    for (i, s) in h.slots.iter().enumerate() {
        let at = SLOT_AT + i * SLOT_LEN;
        b[at..at + 8].copy_from_slice(&s.start.to_le_bytes());
        b[at + 8..at + 16].copy_from_slice(&s.len.to_le_bytes());
        b[at + 16..at + 24].copy_from_slice(&s.generation.to_le_bytes());
        b[at + 24] = s.tries;
        b[at + 25] = match s.state {
            State::Empty => 0,
            State::Trial => 1,
            State::Good => 2,
            State::Bad => 3,
        };
        b[at + 32..at + 64].copy_from_slice(&s.blake3);
    }
    let sum = *blake3::hash(&b[..HASHED]).as_bytes();
    b[HASHED..].copy_from_slice(&sum);
    b
}
