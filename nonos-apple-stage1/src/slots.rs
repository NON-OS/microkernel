// NONOS Operating System (AGPL-3.0-or-later)
//! The two kernel slots of the NONOS boot area, and which kernel to try first.
//! Pure: it reads the header bytes of the area and says in what order to try the
//! slots; the stage reads each slot, checks it as it checks a carried kernel
//! (signatures, then attestation) and enters the first that holds, so a
//! slot that fails the check falls back to the next.
//!
//! The area starts with two copies of its header, at 0 and at HEADER_SPAN,
//! so a write torn by power loss leaves the other copy whole; the copy with
//! the higher sequence number whose own hash holds is the header. Each
//! header names two slots, each a byte range of the area with the kernel
//! generation, a state and, for a kernel on trial, the boots it has left.
//! Little-endian throughout:
//!
//! | at | bytes | |
//! |---|---|---|
//! | 0 | 8 | `NONOSBA1` |
//! | 8 | 8 | sequence |
//! | 16 | 64 x 2 | slot: start, length, generation (u64 each), tries (u8), state (u8), 6 zero, BLAKE3 of the image (32) |
//! | 144 | 32 | BLAKE3 of bytes 0..144 |
//!
//! The kernel, not the stage, writes the header (the stage reads only):
//! it takes a try from a trial slot before anything else it does, and marks
//! the slot good once it has come up.

pub const MAGIC: [u8; 8] = *b"NONOSBA1";
/// Where the second header copy starts, and where slots may begin.
pub const HEADER_SPAN: u64 = 4096;
pub const HEADER_LEN: usize = 176;
const SLOT_AT: usize = 16;
const SLOT_LEN: usize = 64;
const HASHED: usize = SLOT_AT + 2 * SLOT_LEN;
/// The largest kernel image a slot holds.
pub const MAX_IMAGE: u64 = 512 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Empty,
    /// Written by an update and not yet seen to come up.
    Trial,
    Good,
    /// Seen to fail; never tried again.
    Bad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub start: u64,
    pub len: u64,
    pub generation: u64,
    pub tries: u8,
    pub state: State,
    pub blake3: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub sequence: u64,
    pub slots: [Slot; 2],
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or([0; 8]))
}

/// One header copy, or None if it is not whole: wrong magic, a hash that
/// does not hold, an unknown state, or nonzero padding.
pub fn header(b: &[u8]) -> Option<Header> {
    let b = b.get(..HEADER_LEN)?;
    if b[..8] != MAGIC || b[HASHED..] != *blake3::hash(&b[..HASHED]).as_bytes() {
        return None;
    }
    let slot = |i: usize| {
        let s = &b[SLOT_AT + i * SLOT_LEN..SLOT_AT + (i + 1) * SLOT_LEN];
        let state = match s[25] {
            0 => State::Empty,
            1 => State::Trial,
            2 => State::Good,
            3 => State::Bad,
            _ => return None,
        };
        if s[26..32].iter().any(|&p| p != 0) {
            return None;
        }
        Some(Slot {
            start: u64_at(s, 0),
            len: u64_at(s, 8),
            generation: u64_at(s, 16),
            tries: s[24],
            state,
            blake3: s[32..64].try_into().ok()?,
        })
    };
    Some(Header { sequence: u64_at(b, 8), slots: [slot(0)?, slot(1)?] })
}

/// The header of an area whose first bytes are `first` and whose bytes
/// from HEADER_SPAN are `second`: the whole copy with the higher sequence.
pub fn current(first: &[u8], second: &[u8]) -> Option<Header> {
    match (header(first), header(second)) {
        (Some(a), Some(b)) => Some(if b.sequence > a.sequence { b } else { a }),
        (a, b) => a.or(b),
    }
}

/// Whether `s` may be tried in an area of `area_len` bytes: a trial with a
/// try left or a good kernel, lying past both headers and inside the area.
fn bootable(s: &Slot, area_len: u64) -> bool {
    let live = matches!(s.state, State::Good) || (s.state == State::Trial && s.tries > 0);
    let inside = s.start >= 2 * HEADER_SPAN
        && s.start.is_multiple_of(HEADER_SPAN)
        && s.len > 0
        && s.len <= MAX_IMAGE
        && s.start.checked_add(s.len).is_some_and(|end| end <= area_len);
    live && inside
}

/// The slots to try, first first: the newer generation first, so an update
/// on trial runs before the kernel it replaces, which stays as the
/// fallback. Two slots over the same bytes are never both offered.
pub fn order(h: &Header, area_len: u64) -> ([Option<usize>; 2], usize) {
    let mut out = [None; 2];
    let mut n = 0;
    let [a, b] = h.slots;
    let overlap =
        a.start < b.start.saturating_add(b.len) && b.start < a.start.saturating_add(a.len);
    let mut idx = [0usize, 1];
    if b.generation > a.generation {
        idx = [1, 0];
    }
    for i in idx {
        let s = &h.slots[i];
        if bootable(s, area_len) && !(overlap && n == 1) {
            out[n] = Some(i);
            n += 1;
        }
    }
    (out, n)
}

/// Whether `image`, read from slot `s`, is the image the header names; the
/// cheap check before the signatures, which decide whether it boots.
pub fn image_holds(s: &Slot, image: &[u8]) -> bool {
    image.len() as u64 == s.len && *blake3::hash(image).as_bytes() == s.blake3
}
