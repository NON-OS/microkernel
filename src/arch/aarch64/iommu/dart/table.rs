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

//! One DART address space: its tables, walked from the root a stream TTBR
//! names (geometry.rs), and the pages mapped in them (pte.rs). The DART
//! walk is coherent by the rule of the driver, not a device-tree property:
//! Linux apple-dart.c (AsahiLinux/linux 201be96, line 804) sets
//! `coherent_walk` for every DART, io-pgtable-dart.c (line 414) refuses any
//! other, and m1n1 src/dart.c (1c6e5d8) uses only a store barrier. Table
//! stores need no cache maintenance, only the store barrier `unit.rs` puts
//! before each register write. A change reaches a stream once its TLB is
//! flushed (unit.rs). Pure over `Tables`, which hands out zeroed
//! 16 KiB tables of physical memory: tested and fuzzed against a model
//! (userland/apple_proofs).

use super::geometry::{Geometry, PAGE};
use super::pte::{self, Access};
pub use super::table_types::{MapError, Stale, Tables};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    pub geometry: Geometry,
    /// The root table, which the TTBR names of the stream.
    pub root: u64,
}

impl Space {
    pub fn new<T: Tables>(geometry: Geometry, t: &mut T) -> Option<Self> {
        Some(Space { geometry, root: t.alloc()? })
    }

    fn check(&self, iova: u64) -> Result<(), MapError> {
        if !iova.is_multiple_of(PAGE) {
            return Err(MapError::Unaligned);
        }
        if iova >= self.geometry.iova_end() {
            return Err(MapError::OutOfRange);
        }
        Ok(())
    }

    /// The leaf table `iova` falls in, made on the way when `make`.
    fn leaf<T: Tables>(&self, t: &mut T, iova: u64, make: bool) -> Result<Option<u64>, MapError> {
        let mut table = self.root;
        for level in 0..self.geometry.levels - 1 {
            let i = self.geometry.index(iova, level);
            let e = t.read(table, i);
            table = if pte::valid(e) {
                pte::target(e)
            } else if make {
                let next = t.alloc().ok_or(MapError::NoMemory)?;
                t.write(table, i, pte::table(next).ok_or(MapError::NoMemory)?);
                next
            } else {
                return Ok(None);
            };
        }
        Ok(Some(table))
    }

    /// Map the page at device address `iova` to physical `pa`.
    pub fn map<T: Tables>(&self, t: &mut T, iova: u64, pa: u64, a: Access) -> Result<(), MapError> {
        self.check(iova)?;
        if !pa.is_multiple_of(PAGE) {
            return Err(MapError::Unaligned);
        }
        let e = pte::page(pa, a).ok_or(MapError::Unmappable)?;
        let Some(leaf) = self.leaf(t, iova, true)? else { return Err(MapError::NoMemory) };
        let i = self.geometry.index(iova, self.geometry.levels - 1);
        if pte::valid(t.read(leaf, i)) {
            return Err(MapError::Mapped);
        }
        t.write(leaf, i, e);
        Ok(())
    }

    /// Unmap the page at `iova`, or None if none was mapped. The streams'
    /// TLBs may still hold it: the page comes back only through
    /// `Dart::retire`, which flushes them first.
    pub fn unmap<T: Tables>(&self, t: &mut T, iova: u64) -> Option<Stale> {
        self.check(iova).ok()?;
        let leaf = self.leaf(t, iova, false).ok()??;
        let i = self.geometry.index(iova, self.geometry.levels - 1);
        let e = t.read(leaf, i);
        if !pte::valid(e) {
            return None;
        }
        t.write(leaf, i, 0);
        Some(Stale { iova, pa: pte::target(e), root: self.root })
    }

    /// What `iova` reaches now, as the walk of the DART would read it.
    pub fn translate<T: Tables>(&self, t: &mut T, iova: u64) -> Option<(u64, Access)> {
        self.check(iova & !(PAGE - 1)).ok()?;
        let leaf = self.leaf(t, iova & !(PAGE - 1), false).ok()??;
        let e = t.read(leaf, self.geometry.index(iova, self.geometry.levels - 1));
        pte::valid(e).then(|| (pte::target(e) | (iova % PAGE), pte::access(e)))
    }
}
