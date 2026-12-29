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
//! the home's numbers only rise, from where the disk says they stand before
//! the first write; a snapshot never takes the slot of the newer one; and a
//! file is said to be on the disk only once the volume has linked it whole.

use alloc::vec::Vec;

use super::record::{seq_of, HEAD};
use super::wire::{
    drop_of, name, put_of, Put, DELTA, DROP, E_ACCES, E_FULL, E_IO, E_LEN, E_SEQ, FORGET, KEY,
    KEY_MAX, OK, ON_DISK, PUT, SNAPSHOT,
};

/// The most one file of a kept home holds: the room of the largest home.
pub const FILE_MAX: u64 = 64 * 1024 * 1024;

/// The volume did not do what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault;

/// What a restart reads of the data volume: the first bytes of a file.
pub trait Heads {
    /// The first bytes of the linked file `name` (as many as `want`, or the
    /// whole of a shorter one), None when it is not there.
    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault>;
}

/// The data volume, as the writer feeds it (mk_data_feed_*).
pub trait Volume: Heads {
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

/// Where a home stands on the disk: the number of its newer snapshot and
/// the last number of any of its records.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stand {
    pub snapshot: Option<u64>,
    pub last: Option<u64>,
}

impl Stand {
    /// The number the next record of `kind` takes: one past the last, and
    /// for a snapshot of the other parity than the newer one, so that it
    /// takes the older slot.
    pub fn next(&self, kind: u8) -> u64 {
        let n = self.last.map_or(1, |l| l + 1);
        match (kind, self.snapshot) {
            (SNAPSHOT, Some(s)) if (s ^ n) & 1 == 0 => n + 1,
            _ => n,
        }
    }
}

/// The most deltas a home holds after its newer snapshot; the run role
/// takes a snapshot before it would pass it.
pub const DELTAS_MAX: u64 = 4096;

/// How far past the last delta a forget takes away what may be there.
pub const FORGET_PAST: u64 = 16;

/// Where home `home` stands on `vol`: the newer of its two snapshot slots
/// by the number each record says it has, then each delta after it in turn.
/// The volume lists no names, so this is how a restart finds them.
pub fn stand<V: Heads + ?Sized>(vol: &mut V, home: &[u8; 8]) -> Result<Stand, Fault> {
    let mut snapshot = None;
    for slot in [0, 1] {
        if let Some(head) = vol.head(&name(home, SNAPSHOT, slot), HEAD)? {
            let seq = seq_of(&head).ok_or(Fault)?;
            if seq & 1 != slot {
                return Err(Fault);
            }
            snapshot = snapshot.max(Some(seq));
        }
    }
    let mut last = snapshot;
    let mut next = snapshot.map_or(1, |s| s + 1);
    while vol.head(&name(home, DELTA, next), HEAD)?.is_some() {
        last = Some(next);
        next += 1;
        if next - snapshot.unwrap_or(0) > DELTAS_MAX + 1 {
            return Err(Fault);
        }
    }
    Ok(Stand { snapshot, last })
}

/// One keep role's state: the home it writes, where it stands, and the file
/// being fed.
pub struct Writer {
    home: [u8; 8],
    stand: Stand,
    feeding: Option<Feeding>,
}

impl Writer {
    /// The writer for home `home`, standing at `stand`.
    pub fn new(home: [u8; 8], stand: Stand) -> Writer {
        Writer { home, stand, feeding: None }
    }

    /// The writer for home `home`, from where the disk says it stands.
    pub fn recover(home: [u8; 8], vol: &mut dyn Volume) -> Result<Writer, Fault> {
        Ok(Writer::new(home, stand(vol, &home)?))
    }

    pub fn stand(&self) -> Stand {
        self.stand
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
            FORGET if body.is_empty() => self.forget(vol),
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
        if p.kind == KEY {
            return self.put_key(vol, p);
        }
        if p.offset == 0 {
            if self.stand.last.is_some_and(|last| p.seq <= last) {
                return E_SEQ;
            }
            // A snapshot takes the slot of the older one, never the newer.
            let newer = self.stand.snapshot;
            if p.kind == SNAPSHOT && newer.is_some_and(|s| (s ^ p.seq) & 1 == 0) {
                return E_SEQ;
            }
            if p.total > FILE_MAX {
                return E_FULL;
            }
            self.abandon(vol);
            let at = name(&self.home, p.kind, p.seq);
            if p.kind == SNAPSHOT && vol.remove(&at).is_err() {
                return E_IO;
            }
            if vol.begin(&at, &p.sha, p.total).is_err() {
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
        self.stand.last = Some(seq);
        if kind == SNAPSHOT {
            self.stand.snapshot = Some(seq);
        }
        ON_DISK
    }

    /// The home's key, in one chunk and only where none is kept: a key put
    /// over the one the home is sealed under would lose the home. It is
    /// no record, and moves no number.
    fn put_key(&mut self, vol: &mut dyn Volume, p: &Put<'_>) -> u8 {
        if p.seq != 0 || p.offset != 0 || p.chunk.len() as u64 != p.total || p.total == 0 {
            return E_LEN;
        }
        if p.total > KEY_MAX {
            return E_FULL;
        }
        let at = name(&self.home, KEY, 0);
        match vol.head(&at, 1) {
            Ok(None) => {}
            Ok(Some(_)) => return E_SEQ,
            Err(Fault) => return E_IO,
        }
        self.abandon(vol);
        if vol.begin(&at, &p.sha, p.total).is_err() {
            return E_IO;
        }
        if vol.feed(p.chunk).is_err() {
            let _ = vol.end(false);
            return E_IO;
        }
        match vol.end(true) {
            Ok(()) => ON_DISK,
            Err(Fault) => E_IO,
        }
    }

    /// The whole home taken away: its key first, so that from then on none
    /// of it opens whatever is left, then each record it can name: both
    /// snapshot slots, the deltas of the newer one and those a snapshot
    /// before it may have left, and a few past the last.
    fn forget(&mut self, vol: &mut dyn Volume) -> u8 {
        self.abandon(vol);
        if vol.remove(&name(&self.home, KEY, 0)).is_err() {
            return E_IO;
        }
        let from = self.stand.snapshot.map_or(1, |s| s.saturating_sub(DELTAS_MAX + 1).max(1));
        let past = self.stand.last.unwrap_or(0).saturating_add(FORGET_PAST);
        for seq in from..=past {
            if vol.remove(&name(&self.home, DELTA, seq)).is_err() {
                return E_IO;
            }
        }
        for slot in [0, 1] {
            if vol.remove(&name(&self.home, SNAPSHOT, slot)).is_err() {
                return E_IO;
            }
        }
        self.stand = Stand::default();
        OK
    }

    fn drop(&mut self, vol: &mut dyn Volume, kind: u8, seq: u64) -> u8 {
        // What the home stands on stays: the newer snapshot and the deltas
        // after it. Only records a newer snapshot has taken up go.
        let newer = self.stand.snapshot;
        let live = match kind {
            SNAPSHOT => newer == Some(seq) || newer.is_some_and(|s| (s ^ seq) & 1 == 0),
            _ => newer.is_none_or(|s| seq > s),
        };
        if live {
            return E_SEQ;
        }
        if self.feeding.is_some_and(|f| (f.kind, f.seq) == (kind, seq)) {
            self.abandon(vol);
        }
        match vol.remove(&name(&self.home, kind, seq)) {
            Ok(()) => OK,
            Err(Fault) => E_IO,
        }
    }
}
