// What the NONOS selector says to net.sockets and reads back from it, with
// no system call in it, so a host proof (userland/mio_ready_proofs) checks
// it against net.sockets' own encoder and drives every path.
//
// net.sockets pushes readiness instead of being polled: WATCH a socket for
// the selecting thread, and a doorbell ("NRDY") lands in that thread's own
// inbox when it rises; ARM acknowledges the last doorbell and answers what
// is yet to be told. A waker in another thread rings the same inbox with
// "NBRK". The layouts are net.sockets' (capsule_net_sockets/src/watch).

use std::time::Duration;

pub const OP_WATCH: u16 = 15;
pub const OP_UNWATCH: u16 = 16;
pub const OP_ARM: u16 = 17;

pub const READ: u8 = 0x01;
pub const WRITE: u8 = 0x02;
pub const HUP: u8 = 0x04;
pub const ERR: u8 = 0x08;

const MAGIC: [u8; 4] = *b"NRDY";
const VERSION: u16 = 1;
pub const HEADER: usize = 22;
pub const ENTRY: usize = 12;
const MAX_ENTRIES: usize = 340;
/// Room for the largest doorbell or ARM reply.
pub const DOORBELL_MAX: usize = HEADER + MAX_ENTRIES * ENTRY;

/// What a sibling thread sends to wake the selecting one.
pub const BREAK: [u8; 4] = *b"NBRK";

/// A doorbell or an ARM reply: its seq (0 in an ARM reply) and each
/// ready registration's token and bits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bell {
    pub seq: u64,
    pub entries: Vec<(u64, u8)>,
}

/// Read a doorbell strictly, as net.sockets' own reader does: a short
/// buffer, another magic or version, more entries than fit or than are
/// present, flags it does not know, or an entry with no bits or bits
/// outside the four defined, and it is not a doorbell.
pub fn parse(buf: &[u8]) -> Option<Bell> {
    let h = buf.get(..HEADER)?;
    if h[0..4] != MAGIC || u16::from_le_bytes([h[4], h[5]]) != VERSION {
        return None;
    }
    let count = usize::from(u16::from_le_bytes([h[18], h[19]]));
    if count > MAX_ENTRIES || h[20] > 1 || h[21] != 0 {
        return None;
    }
    let body = buf.get(HEADER..HEADER + count * ENTRY)?;
    let mut entries = Vec::with_capacity(count);
    for e in body.chunks_exact(ENTRY) {
        let mut token = [0u8; 8];
        token.copy_from_slice(&e[0..8]);
        let bits = u32::from_le_bytes([e[8], e[9], e[10], e[11]]);
        let bits = u8::try_from(bits).ok().filter(|b| *b != 0 && b & !0x0F == 0)?;
        entries.push((u64::from_le_bytes(token), bits));
    }
    let mut seq = [0u8; 8];
    seq.copy_from_slice(&h[10..18]);
    Some(Bell { seq: u64::from_le_bytes(seq), entries })
}

/// Whether `buf` is a sibling thread's wake.
pub fn is_break(buf: &[u8]) -> bool {
    buf.get(..4) == Some(&BREAK[..])
}

/// The token a registration in `slot` is watched under: its slot and the
/// generation it was registered in, so a doorbell for a slot since reused
/// is told apart and dropped.
pub fn token_of(slot: usize, gen: u32) -> u64 {
    (u64::from(gen) << 32) | (slot as u64 & 0xFFFF_FFFF)
}

/// The slot and generation a token names.
pub fn slot_of(token: u64) -> (usize, u32) {
    ((token & 0xFFFF_FFFF) as usize, (token >> 32) as u32)
}

/// The body of a WATCH of `handle` for `interest`, rung in `waiter`.
pub fn watch_body(handle: u32, interest: u8, token: u64, waiter: u32) -> [u8; 20] {
    let mut b = [0u8; 20];
    b[0..4].copy_from_slice(&handle.to_le_bytes());
    b[4] = interest;
    b[8..16].copy_from_slice(&token.to_le_bytes());
    b[16..20].copy_from_slice(&waiter.to_le_bytes());
    b
}

/// How long an inbox receive waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// Not at all: a poll that only looks.
    Look,
    /// Until something comes.
    Forever,
    /// At most this many milliseconds.
    Ms(u64),
}

/// mio's timeout as an inbox wait. The clock is in milliseconds, so a
/// sub-millisecond deadline rounds up rather than spinning.
pub fn wait_for(timeout: Option<Duration>) -> Wait {
    match timeout {
        None => Wait::Forever,
        Some(t) if t.is_zero() => Wait::Look,
        Some(t) => {
            let ms = t.as_millis() + u128::from(t.subsec_nanos() % 1_000_000 != 0);
            Wait::Ms(u64::try_from(ms).unwrap_or(u64::MAX - 1).max(1))
        }
    }
}

/// The shorter of two waits.
pub fn shorter(a: Wait, b: Wait) -> Wait {
    match (a, b) {
        (Wait::Look, _) | (_, Wait::Look) => Wait::Look,
        (Wait::Forever, w) | (w, Wait::Forever) => w,
        (Wait::Ms(x), Wait::Ms(y)) => Wait::Ms(x.min(y)),
    }
}

/// What mio is told for bits a doorbell carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Told {
    pub readable: bool,
    pub writable: bool,
    pub read_closed: bool,
    pub error: bool,
}

/// A hang-up is readable too, so a reader comes to find the end of the
/// stream; an error is reported to both directions' waiters.
pub fn told(bits: u8) -> Told {
    Told {
        readable: bits & (READ | HUP | ERR) != 0,
        writable: bits & (WRITE | ERR) != 0,
        read_closed: bits & HUP != 0,
        error: bits & ERR != 0,
    }
}
