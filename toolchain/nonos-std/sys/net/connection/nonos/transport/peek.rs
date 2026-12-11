// What the next read of a socket would hand back, left for it: net.sockets'
// PEEK (capsule_net_sockets server/handlers/peek.rs), which takes the bytes
// off the transport and holds them for that read. A peek waits as a read
// does: until there are bytes, its deadline lapses (TimedOut), or, for a
// stream, OP_POLL says the peer has finished (end of stream, Ok(0)).
//
// `seq` is the number the next read of the socket will carry. A read of that
// number whose answer never arrived took bytes that come first in the
// stream, and net.sockets answers the peek with those.

use super::consts::{BODY, OP_PEEK, OP_POLL};
use super::ipc::{sk, sk_status, status_error};
use crate::io;
use crate::time::{Duration, Instant};

// The statuses a read with nothing to give yet is answered with.
const E_NO_TRANSPORT: u16 = 6;
const E_RX_EMPTY: u16 = 18;
// The bit of OP_POLL for a peer that has finished, nothing left to read.
const POLL_FINISHED: u8 = 0x04;

pub(crate) fn peek(
    handle: u32,
    buf: &mut [u8],
    seq: u32,
    timeout_ms: u64,
    stream: bool,
) -> io::Result<usize> {
    if buf.is_empty() {
        return Ok(0);
    }
    let mut body = [0u8; 12];
    body[0..4].copy_from_slice(&handle.to_le_bytes());
    body[4..8].copy_from_slice(&seq.to_le_bytes());
    body[8..12].copy_from_slice(&(buf.len() as u32).to_le_bytes());
    let deadline = (timeout_ms != 0).then(|| Instant::now() + Duration::from_millis(timeout_ms));
    let mut nap = 1u64;
    loop {
        let left = match deadline {
            Some(d) => match d.checked_duration_since(Instant::now()) {
                Some(left) if !left.is_zero() => left.as_millis().max(1) as u64,
                _ => return Err(io::Error::from(io::ErrorKind::TimedOut)),
            },
            None => 0,
        };
        match sk_status(OP_PEEK, &body, buf.len(), left)? {
            Ok(rx) if rx.len() > BODY => {
                let data = &rx[BODY..];
                let n = data.len().min(buf.len());
                buf[..n].copy_from_slice(&data[..n]);
                return Ok(n);
            }
            Ok(_) | Err(E_NO_TRANSPORT | E_RX_EMPTY) => {}
            Err(status) => return Err(status_error(OP_PEEK, status)),
        }
        // Nothing yet: a stream whose peer has finished has reached its end.
        // A poll that fails says nothing (the split stack does not serve it).
        if stream {
            if let Ok(rx) = sk(OP_POLL, &handle.to_le_bytes(), 1) {
                if rx.get(BODY).is_some_and(|b| b & POLL_FINISHED != 0) {
                    return Ok(0);
                }
            }
        }
        crate::thread::sleep(Duration::from_millis(nap));
        nap = (nap * 2).min(10);
    }
}
