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

//! The SART as the kernel uses it: a range is allowed, and taken back by the
//! same range. An entry the firmware set is never written: any slot with a
//! nonzero register that this kernel did not write counts as the
//! firmware's, from then on. (Linux looks at the flags alone, `apple_sart_probe`;
//! this is stricter.) Every write is read back. Pure
//! over `Regs`; sart_slot.rs reads and writes one entry.

use super::aic::Regs;
pub use super::sart_layout::*;

pub struct Sart<R: Regs> {
    pub regs: R,
    pub(super) version: SartVersion,
    /// Slots set by the firmware, one bit each.
    firmware: u16,
    ours: [Option<Entry>; ENTRIES],
}

impl<R: Regs> Sart<R> {
    /// The SART behind a node of this name; a name without a layout is
    /// refused before any register is read.
    pub fn probe(regs: R, compatible: &[u8]) -> Result<Self, SartError> {
        let version = SartVersion::select(compatible)?;
        let mut s = Sart { regs, version, firmware: 0, ours: [None; ENTRIES] };
        for i in 0..ENTRIES {
            s.see(i, s.load(i));
        }
        Ok(s)
    }

    /// The slots held to be the firmware's, one bit each.
    pub fn firmware(&self) -> u16 {
        self.firmware
    }

    /// Entries of this kernel that are, or may be, live.
    pub fn held(&self) -> usize {
        self.ours.iter().flatten().count()
    }

    fn see(&mut self, i: usize, raw: Entry) {
        if self.ours[i].is_none() && raw != Entry::default() {
            self.firmware |= 1 << i;
        }
    }

    /// Let DMA reach `[pa, pa + len)`. After `Stuck` it may reach it all the
    /// same, so the memory is not to be freed; after any other error it
    /// cannot.
    pub fn allow(&mut self, pa: u64, len: u64) -> Result<(), SartError> {
        let entry = self.version.encode(pa, len)?;
        let mut free = None;
        for i in 0..ENTRIES {
            let raw = self.load(i);
            self.see(i, raw);
            if self.ours[i].is_some_and(|e| e != raw) {
                return Err(SartError::Changed(i as u8));
            }
            let (start, end) = self.version.range(raw);
            if start < end && pa < end && start < pa + len {
                return Err(SartError::Overlap(i as u8));
            }
            if free.is_none() && self.ours[i].is_none() && self.firmware & (1 << i) == 0 {
                free = Some(i);
            }
        }
        let i = free.ok_or(SartError::Full)?;
        self.store(i, entry);
        if self.load(i) == entry {
            self.ours[i] = Some(entry);
            return Ok(());
        }
        if self.clear(i) {
            return Err(SartError::NotWritten(i as u8));
        }
        self.ours[i] = Some(entry);
        Err(SartError::Stuck(i as u8))
    }

    /// Take back a range allowed before, whole. On an error DMA may still
    /// reach it.
    pub fn remove(&mut self, pa: u64, len: u64) -> Result<(), SartError> {
        let entry = self.version.encode(pa, len)?;
        let i = self.ours.iter().position(|e| *e == Some(entry)).ok_or(SartError::NotOurs)?;
        if self.load(i) != entry {
            return Err(SartError::Changed(i as u8));
        }
        if !self.clear(i) {
            return Err(SartError::Stuck(i as u8));
        }
        self.ours[i] = None;
        Ok(())
    }
}
