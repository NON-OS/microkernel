// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! An NEVL log opened again after the run writing it was interrupted: its
//! records are walked to rebuild the chain, a record cut short at the end
//! is dropped, and new records follow on in the same log, their times
//! counted from the start of the header so they never run back.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nonos_hash::sha256;

use super::writer::{Nevl, CHAIN_DOMAIN, SEAL};

fn bad(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

fn le<const N: usize>(b: &[u8], at: usize) -> [u8; N] {
    let mut out = [0u8; N];
    out.copy_from_slice(&b[at..at + N]);
    out
}

impl Nevl {
    pub fn reopen(path: &Path) -> io::Result<Nevl> {
        let bytes = fs::read(path)?;
        let header = bytes.get(..32).filter(|h| h.starts_with(b"NEVL\x01\x00\x20\x00"));
        let header = header.ok_or_else(|| bad("the log has no NEVL v1 header"))?;
        let (log_id, start_ms) = (le::<16>(header, 8), u64::from_le_bytes(le(header, 24)));
        let mut chain = sha256(&[CHAIN_DOMAIN, header].concat());
        let (mut at, mut next_seq, mut last_t, mut since_seal) = (32, 0u64, 0u64, 0u64);
        while let Some(head) = bytes.get(at..at + 24) {
            let len = u32::from_le_bytes(le(head, 20)) as usize;
            let Some(record) = bytes.get(at..at + 24 + len) else { break };
            if u64::from_le_bytes(le(head, 0)) != next_seq {
                return Err(bad("a record of the log is out of sequence"));
            }
            let kind = u16::from_le_bytes(le(head, 16));
            if kind == SEAL && record[24..] != chain {
                return Err(bad("a seal of the log does not match its chain"));
            }
            since_seal = if kind == SEAL { 0 } else { since_seal + 1 };
            last_t = u64::from_le_bytes(le(head, 8));
            chain = sha256(&[&chain[..], record].concat());
            (next_seq, at) = (next_seq + 1, at + 24 + len);
        }
        let file = OpenOptions::new().append(true).open(path)?;
        file.set_len(at as u64)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let ago = Duration::from_millis(now.saturating_sub(start_ms));
        let began = Instant::now().checked_sub(ago).unwrap_or_else(Instant::now);
        Ok(Nevl { file, chain, log_id, next_seq, last_t, since_seal, began })
    }
}
