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

//! The run role's side of a kept home, with no I/O of its own: each fsync's
//! changes sealed as one delta and handed to the keep role, and the fsync
//! answered only once the keep role says the delta is on the disk. The home
//! key is held here alone and wiped when the keeper goes.

use alloc::vec::Vec;

use super::dirty::Dirty;
use super::record::{encode, hash, seal, Files, Place, Step, FIRST, NONCE};
use super::rule::{Stand, DELTAS_MAX};
use super::wire::{DELTA, SNAPSHOT};

/// What the keep role and the disk are to the keeper.
pub trait Keep {
    /// Hand record `sealed` of `kind` and number `seq` to the keep role;
    /// true once it says the record is on the disk.
    fn put(&mut self, kind: u8, seq: u64, sealed: &[u8]) -> bool;
    /// The hash of the record of `kind` and `seq` on the disk, if one is
    /// there: what a put whose answer was lost left behind.
    fn there(&mut self, kind: u8, seq: u64) -> Option<[u8; 32]>;
    /// Take away a record a newer snapshot took up; it may fail.
    fn drop(&mut self, kind: u8, seq: u64);
}

/// Why a write is not on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unkept {
    /// The record could not be made (a step past what it holds).
    Record,
    /// The keep role did not take it, and the disk does not hold it.
    Disk,
}

pub struct Keeper {
    home: [u8; 8],
    key: [u8; 32],
    stand: Stand,
    /// The hash of the newest record on the disk.
    prev: [u8; 32],
    /// Deltas since the newer snapshot.
    deltas: u64,
    /// The disk holds a record this keeper did not make: it keeps nothing
    /// more, rather than write a home it cannot follow.
    broken: bool,
    pub dirty: Dirty,
}

impl Keeper {
    /// The keeper of home `home` under `key`, standing at `stand`, whose
    /// newest record has hash `prev` and comes `deltas` after its snapshot.
    pub fn new(home: [u8; 8], key: [u8; 32], stand: Stand, prev: [u8; 32], deltas: u64) -> Keeper {
        Keeper { home, key, stand, prev, deltas, broken: false, dirty: Dirty::default() }
    }

    pub fn stand(&self) -> Stand {
        self.stand
    }

    pub fn home(&self) -> [u8; 8] {
        self.home
    }

    /// Whether the next delta needs a snapshot first.
    pub fn full(&self) -> bool {
        self.deltas >= DELTAS_MAX
    }

    /// The fsync of `path` (None for a folder), whose bytes are `data`:
    /// what changed made durable as one delta.
    pub fn sync(
        &mut self,
        path: Option<&[u8]>,
        data: &[u8],
        nonce: &mut dyn FnMut() -> [u8; NONCE],
        keep: &mut dyn Keep,
    ) -> Result<(), Unkept> {
        let steps = self.dirty.steps(path, data);
        if steps.is_empty() {
            return Ok(());
        }
        self.record(DELTA, &steps, nonce, keep)?;
        self.dirty.done(path);
        Ok(())
    }

    /// The whole home `files` as a snapshot, taking the older slot; then the
    /// records it took up are taken away.
    pub fn snapshot(
        &mut self,
        files: &Files,
        nonce: &mut dyn FnMut() -> [u8; NONCE],
        keep: &mut dyn Keep,
    ) -> Result<(), Unkept> {
        let older = self.stand.snapshot;
        let mut steps = Vec::new();
        for (path, bytes) in files {
            steps.push(Step::Size { path: path.clone(), size: bytes.len() as u64 });
            if !bytes.is_empty() {
                steps.push(Step::Write { path: path.clone(), offset: 0, bytes: bytes.clone() });
            }
        }
        let first_delta = older.map_or(1, |s| s + 1);
        let before = self.stand.last;
        self.record(SNAPSHOT, &steps, nonce, keep)?;
        if let Some(last) = before {
            (first_delta..=last).for_each(|seq| keep.drop(DELTA, seq));
        }
        if let Some(s) = older {
            keep.drop(SNAPSHOT, s);
        }
        Ok(())
    }

    fn record(
        &mut self,
        kind: u8,
        steps: &[Step],
        nonce: &mut dyn FnMut() -> [u8; NONCE],
        keep: &mut dyn Keep,
    ) -> Result<(), Unkept> {
        if self.broken {
            return Err(Unkept::Disk);
        }
        let plain = encode(steps).ok_or(Unkept::Record)?;
        let seq = self.stand.next(kind);
        let prev = if kind == SNAPSHOT { FIRST } else { self.prev };
        let place = Place { home: self.home, kind, seq, prev };
        let sealed = seal(&self.key, &nonce(), &place, &plain).ok_or(Unkept::Record)?;
        let h = hash(&sealed);
        // A put whose answer was lost may be on the disk all the same: its
        // number is then used, and taken as on the disk only if it is this.
        if !keep.put(kind, seq, &sealed) {
            match keep.there(kind, seq) {
                Some(there) if there == h => {}
                Some(_) => {
                    self.broken = true;
                    return Err(Unkept::Disk);
                }
                None => return Err(Unkept::Disk),
            }
        }
        self.stand.last = Some(seq);
        self.prev = h;
        match kind {
            SNAPSHOT => {
                self.stand.snapshot = Some(seq);
                self.deltas = 0;
            }
            _ => self.deltas += 1,
        }
        Ok(())
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        // The home key goes with its program (piece 7 wipes it on stop too).
        for b in self.key.iter_mut() {
            // SAFETY: a plain write through a live &mut u8, kept by volatile.
            unsafe { core::ptr::write_volatile(b, 0) };
        }
    }
}
