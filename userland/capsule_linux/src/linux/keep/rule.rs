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

//! The keep role's writer: what it takes from the run role and how it feeds
//! the data volume, with no I/O of its own. Only the run role is answered;
//! only the names of the home this keep role was started for are written;
//! each kind's numbers only rise; a file is said to be on the disk only once
//! the volume has linked it whole.

use super::wire::{
    drop_of, name, put_of, Put, DROP, E_ACCES, E_FULL, E_IO, E_LEN, E_SEQ, OK, ON_DISK, PUT,
    SNAPSHOT,
};

/// The most one file of a kept home holds: the room of the largest home.
pub const FILE_MAX: u64 = 64 * 1024 * 1024;

/// The volume did not do what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault;

/// The data volume, as the writer feeds it (mk_data_feed_*).
pub trait Volume {
    /// Begin a file of `total` bytes with SHA-256 `sha`.
    fn begin(&mut self, name: &[u8], sha: &[u8; 32], total: u64) -> Result<(), Fault>;
    fn feed(&mut self, chunk: &[u8]) -> Result<(), Fault>;
    /// Finish: with `keep`, link it under its name if every byte came and
    /// its hash is the one named; without, discard the stream.
    fn end(&mut self, keep: bool) -> Result<(), Fault>;
    fn remove(&mut self, name: &[u8]) -> Result<(), Fault>;
}

/// The file being fed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Feeding {
    kind: u8,
    seq: u64,
    total: u64,
    sha: [u8; 32],
    done: u64,
}

/// One keep role's state: the home it writes, the last number of each kind
/// on the disk, and the file being fed.
pub struct Writer {
    home: [u8; 8],
    last: [Option<u64>; 2],
    feeding: Option<Feeding>,
}

impl Writer {
    /// The writer for home `home`, whose last delta and snapshot numbers on
    /// the disk are `last`.
    pub fn new(home: [u8; 8], last: [Option<u64>; 2]) -> Writer {
        Writer { home, last, feeding: None }
    }

    pub fn last(&self, kind: u8) -> Option<u64> {
        self.last[usize::from(kind == SNAPSHOT)]
    }

    /// The answer to request `op` with `body`; `from_run` when its sender is
    /// the run role, as the kernel names the sender.
    pub fn answer(&mut self, vol: &mut dyn Volume, from_run: bool, op: u8, body: &[u8]) -> u8 {
        if !from_run {
            return E_ACCES;
        }
        match op {
            PUT => put_of(body).map_or(E_LEN, |p| self.put(vol, &p)),
            DROP => drop_of(body).map_or(E_LEN, |(kind, seq)| self.drop(vol, kind, seq)),
            _ => E_LEN,
        }
    }

    /// The file being fed is put down unlinked: the run role left, or a
    /// new file began over it.
    pub fn abandon(&mut self, vol: &mut dyn Volume) {
        if self.feeding.take().is_some() {
            let _ = vol.end(false);
        }
    }

    fn put(&mut self, vol: &mut dyn Volume, p: &Put<'_>) -> u8 {
        if p.offset == 0 {
            if self.last(p.kind).is_some_and(|last| p.seq <= last) {
                return E_SEQ;
            }
            if p.total > FILE_MAX {
                return E_FULL;
            }
            self.abandon(vol);
            if vol.begin(&name(&self.home, p.kind, p.seq), &p.sha, p.total).is_err() {
                return E_IO;
            }
            self.feeding =
                Some(Feeding { kind: p.kind, seq: p.seq, total: p.total, sha: p.sha, done: 0 });
        }
        let Some(f) = self.feeding.as_mut() else { return E_SEQ };
        let same = (f.kind, f.seq, f.total, f.sha) == (p.kind, p.seq, p.total, p.sha);
        if !same || f.done != p.offset {
            return E_SEQ;
        }
        if !p.chunk.is_empty() && vol.feed(p.chunk).is_err() {
            self.abandon(vol);
            return E_IO;
        }
        f.done += p.chunk.len() as u64;
        if f.done < f.total {
            return OK;
        }
        let (kind, seq) = (f.kind, f.seq);
        self.feeding = None;
        if vol.end(true).is_err() {
            return E_IO;
        }
        self.last[usize::from(kind == SNAPSHOT)] = Some(seq);
        ON_DISK
    }

    fn drop(&mut self, vol: &mut dyn Volume, kind: u8, seq: u64) -> u8 {
        if self.feeding.is_some_and(|f| (f.kind, f.seq) == (kind, seq)) {
            self.abandon(vol);
        }
        match vol.remove(&name(&self.home, kind, seq)) {
            Ok(()) => OK,
            Err(Fault) => E_IO,
        }
    }
}
