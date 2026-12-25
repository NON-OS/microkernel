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

//! A stick as the kernel would serve it, over an image the Linux tools
//! made: in or out, a generation that moves with each medium, the rights
//! granted, and a cache of its own, so a write sits there until a flush
//! puts it on the medium, as a real stick's does.

use std::collections::BTreeMap;

use nonos_drives::{Stat, Stick, StickError};

pub const SECTOR: usize = 512;

pub struct FakeStick {
    pub medium: Vec<u8>,
    pub cache: BTreeMap<u64, Vec<u8>>,
    pub present: bool,
    pub generation: u32,
    pub may_read: bool,
    pub may_write: bool,
    pub flush_fails: bool,
    pub flushes: u32,
    pub writes: u32,
    pub reads: u32,
}

impl FakeStick {
    pub fn new(medium: Vec<u8>) -> Self {
        FakeStick {
            medium,
            cache: BTreeMap::new(),
            present: true,
            generation: 1,
            may_read: true,
            may_write: true,
            flush_fails: false,
            flushes: 0,
            writes: 0,
            reads: 0,
        }
    }

    /// Another medium in its place, as the driver serves one afresh.
    pub fn swap(&mut self, medium: Vec<u8>) {
        self.medium = medium;
        self.cache.clear();
        self.generation += 1;
    }
}

impl Stick for FakeStick {
    fn stat(&mut self) -> Result<Option<Stat>, StickError> {
        if !self.may_read {
            return Err(StickError::NoRight);
        }
        let sectors = (self.medium.len() / SECTOR) as u64;
        Ok(self.present.then_some(Stat { sectors, generation: self.generation }))
    }

    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), StickError> {
        if !self.may_read {
            return Err(StickError::NoRight);
        }
        if !self.present {
            return Err(StickError::Device);
        }
        self.reads += 1;
        for (i, chunk) in out.chunks_exact_mut(SECTOR).enumerate() {
            let at = lba + i as u64;
            match self.cache.get(&at) {
                Some(s) => chunk.copy_from_slice(s),
                None => {
                    let from = at as usize * SECTOR;
                    let src = self.medium.get(from..from + SECTOR).ok_or(StickError::Device)?;
                    chunk.copy_from_slice(src);
                }
            }
        }
        Ok(())
    }

    fn write(&mut self, generation: u32, lba: u64, data: &[u8]) -> Result<(), StickError> {
        if !self.may_write {
            return Err(StickError::NoRight);
        }
        if !self.present || generation != self.generation {
            return Err(StickError::Swapped);
        }
        self.writes += 1;
        for (i, chunk) in data.chunks_exact(SECTOR).enumerate() {
            self.cache.insert(lba + i as u64, chunk.to_vec());
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), StickError> {
        if !self.may_write {
            return Err(StickError::NoRight);
        }
        if self.flush_fails || !self.present {
            return Err(StickError::Device);
        }
        self.flushes += 1;
        for (lba, s) in core::mem::take(&mut self.cache) {
            let at = lba as usize * SECTOR;
            self.medium[at..at + SECTOR].copy_from_slice(&s);
        }
        Ok(())
    }
}
