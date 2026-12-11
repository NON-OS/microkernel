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

//! Mapping into a domain and out of it (set.rs). Whole 16 KiB pages only:
//! a DART page is 16 KiB, so a smaller grant would hand the device the
//! rest of the page around it. An unmapped page is out of every stream
//! TLB before `unmap` returns, so the caller may reuse it.

use super::geometry::PAGE;
use super::pte::Access;
use super::set::{DartSet, SetError, Unit};
use super::table::{Space, Stale, Tables};
use super::unit::{DartError, DartRegs};

fn pages(iova: u64, pa: u64, len: u64) -> Result<u64, SetError> {
    if len == 0 || !(iova | pa | len).is_multiple_of(PAGE) {
        return Err(SetError::Unaligned);
    }
    iova.checked_add(len).ok_or(SetError::Unaligned)?;
    pa.checked_add(len).ok_or(SetError::Unaligned)?;
    Ok(len / PAGE)
}

/// Out of every TLB that may hold it. A DART not reset yet has no stream
/// attached, so nothing holds it.
fn retire<R: DartRegs + Copy>(unit: &Unit<R>, stale: Stale) -> Result<(), DartError> {
    match &unit.dart {
        Some(dart) => dart.retire(stale).map(|_| ()).map_err(|(e, _kept)| e),
        None => {
            drop(stale);
            Ok(())
        }
    }
}

impl<R: DartRegs + Copy> DartSet<R> {
    fn bound(&self, at: usize) -> Result<(usize, Space), SetError> {
        let d = self.domains.get(at).copied().flatten().ok_or(SetError::NoDomain)?;
        d.bound.ok_or(SetError::Unbound)
    }

    /// Map `[pa, pa + len)` at device address `iova`. All of it, or none:
    /// a page that fails takes the ones before it back out, and if they
    /// will not come out the range is `Stranded`.
    pub fn map<T: Tables>(
        &mut self,
        at: usize,
        (iova, pa, len): (u64, u64, u64),
        access: Access,
        t: &mut T,
    ) -> Result<(), SetError> {
        let (u, space) = self.bound(at)?;
        for i in 0..pages(iova, pa, len)? {
            if let Err(e) = space.map(t, iova + i * PAGE, pa + i * PAGE, access) {
                return match self.unmap(at, iova, i * PAGE, t) {
                    Ok(()) => Err(SetError::Map(e)),
                    Err(_) => Err(SetError::Stranded),
                };
            }
        }
        // The tables are stored before the caller hands the address out.
        self.units[u].regs.barrier();
        Ok(())
    }

    /// Unmap `[iova, iova + len)`; `Ok` once the TLB of no stream holds any of
    /// it. Pages with nothing mapped are passed over and reported after the
    /// rest are out. A flush that sticks stops at once: what is left stays
    /// mapped and the caller keeps the memory behind it.
    pub fn unmap<T: Tables>(
        &mut self,
        at: usize,
        iova: u64,
        len: u64,
        t: &mut T,
    ) -> Result<(), SetError> {
        let (u, space) = self.bound(at)?;
        if len == 0 {
            return Ok(());
        }
        let mut missing = false;
        for i in 0..pages(iova, 0, len)? {
            match space.unmap(t, iova + i * PAGE) {
                Some(stale) => retire(&self.units[u], stale).map_err(SetError::Dart)?,
                None => missing = true,
            }
        }
        if missing {
            return Err(SetError::NotMapped);
        }
        Ok(())
    }
}
