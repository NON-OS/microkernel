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

//! An NEVL v1 log written as it grows: the 32-byte header, then each record
//! (a 24-byte head and its body) folded into the SHA-256 chain, and a seal
//! over the chain every SEAL_EVERY records and when the log is closed.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use nonos_hash::sha256;

pub const SEAL_EVERY: u64 = 256;
pub(super) const CHAIN_DOMAIN: &[u8] = b"NONOS.eventlog.chain.v1";
pub(super) const SEAL: u16 = 0x0001;

pub struct Nevl {
    pub(super) file: File,
    pub(super) chain: [u8; 32],
    pub(super) log_id: [u8; 16],
    pub(super) next_seq: u64,
    pub(super) last_t: u64,
    pub(super) since_seal: u64,
    pub(super) began: Instant,
}

impl Nevl {
    /// A new log at `path`, with a random id and the start time of the today.
    pub fn create(path: &Path) -> io::Result<Nevl> {
        let mut log_id = [0u8; 16];
        File::open("/dev/urandom")?.read_exact(&mut log_id)?;
        let start_ms =
            SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Nevl::with_header(path, log_id, start_ms)
    }

    pub fn with_header(path: &Path, log_id: [u8; 16], start_ms: u64) -> io::Result<Nevl> {
        let mut header = Vec::with_capacity(32);
        header.extend_from_slice(b"NEVL");
        header.extend_from_slice(&1u16.to_le_bytes());
        header.extend_from_slice(&32u16.to_le_bytes());
        header.extend_from_slice(&log_id);
        header.extend_from_slice(&start_ms.to_le_bytes());
        let mut file = File::create(path)?;
        file.write_all(&header)?;
        let chain = sha256(&[CHAIN_DOMAIN, &header].concat());
        Ok(Nevl {
            file,
            chain,
            log_id,
            next_seq: 0,
            last_t: 0,
            since_seal: 0,
            began: Instant::now(),
        })
    }

    /// Appends a record of `kind` now; seals when a stretch is full.
    pub fn append(&mut self, kind: u16, body: &[u8]) -> io::Result<()> {
        let now = self.began.elapsed().as_millis() as u64;
        self.push(now, kind, body)?;
        self.since_seal += 1;
        if self.since_seal == SEAL_EVERY {
            self.seal()?;
        }
        Ok(())
    }

    /// A seal over every record so far.
    pub fn seal(&mut self) -> io::Result<()> {
        let chain = self.chain;
        self.push(self.last_t, SEAL, &chain)?;
        self.since_seal = 0;
        Ok(())
    }

    /// Milliseconds since the log began.
    pub fn elapsed_ms(&self) -> u32 {
        u32::try_from(self.began.elapsed().as_millis()).unwrap_or(u32::MAX)
    }

    pub fn chain(&self) -> [u8; 32] {
        self.chain
    }

    pub fn log_id(&self) -> [u8; 16] {
        self.log_id
    }

    /// The sequence number the next record will have.
    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    fn push(&mut self, t_ms: u64, kind: u16, body: &[u8]) -> io::Result<()> {
        let t_ms = t_ms.max(self.last_t);
        let mut record = Vec::with_capacity(24 + body.len());
        record.extend_from_slice(&self.next_seq.to_le_bytes());
        record.extend_from_slice(&t_ms.to_le_bytes());
        record.extend_from_slice(&kind.to_le_bytes());
        // The source is the high byte of the kind.
        record.extend_from_slice(&(kind >> 8).to_le_bytes());
        record.extend_from_slice(&(body.len() as u32).to_le_bytes());
        record.extend_from_slice(body);
        self.file.write_all(&record)?;
        self.chain = sha256(&[&self.chain[..], &record].concat());
        self.next_seq += 1;
        self.last_t = t_ms;
        Ok(())
    }
}
