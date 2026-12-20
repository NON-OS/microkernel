// NONOS Operating System (AGPL-3.0-or-later)

//! The part of `nonos_tls` the gateway wire of net.nym calls, with a session
//! that marks its records instead of sealing them. A hello is written as a
//! handshake record and a body as an application record, each with its type
//! byte first, the shapes TLS gives them on the wire; the peer refuses the
//! handshake when `REFUSE` is set.

use std::sync::atomic::{AtomicBool, Ordering};

pub const HANDSHAKE: u8 = 0x16;
pub const APPLICATION: u8 = 0x17;
pub static REFUSE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionError {
    Io,
    Handshake,
}

pub trait Io {
    fn write_all(&mut self, data: &[u8]) -> Result<(), SessionError>;
    fn read(&mut self, into: &mut [u8]) -> Result<usize, SessionError>;
}

pub fn rtc_now() -> u64 {
    20261220000000
}

pub mod stream {
    use super::*;

    pub struct Stream {
        pub host: Vec<u8>,
    }

    pub fn connect<S: Io>(io: &mut S, host: &[u8], _now: u64) -> Result<Stream, SessionError> {
        io.write_all(&[HANDSHAKE, 0x03, 0x01, 0, 1, 1])?;
        if REFUSE.load(Ordering::SeqCst) {
            return Err(SessionError::Handshake);
        }
        Ok(Stream { host: host.to_vec() })
    }

    impl Stream {
        pub fn write_all<S: Io>(&mut self, io: &mut S, body: &[u8]) -> Result<(), SessionError> {
            let mut record = vec![APPLICATION];
            record.extend_from_slice(body);
            io.write_all(&record)
        }

        pub fn read<S: Io>(&mut self, io: &mut S) -> Result<Vec<u8>, SessionError> {
            let mut buf = [0u8; 256];
            let n = io.read(&mut buf)?;
            Ok(buf[..n].to_vec())
        }

        pub fn is_done(&self) -> bool {
            false
        }
    }
}
