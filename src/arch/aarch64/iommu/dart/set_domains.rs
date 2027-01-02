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

//! Domains made and joined (set.rs); set_off.rs takes them apart.

use super::left::Left;
use super::set::{DartSet, Domain, SetError};
use super::table::{Space, Tables};
use super::unit::{Dart, DartError, DartRegs};

impl<R: DartRegs + Copy> DartSet<R> {
    /// A fresh domain, with no tables and no stream yet: its slot.
    pub fn allocate(&mut self) -> Result<usize, SetError> {
        let at = self.domains.iter().position(Option::is_none).ok_or(SetError::Exhausted)?;
        self.domains[at] = Some(Domain::EMPTY);
        Ok(at)
    }

    pub(super) fn domain(&self, at: usize) -> Result<Domain, SetError> {
        self.domains.get(at).copied().flatten().ok_or(SetError::NoDomain)
    }

    /// Translate stream `sid` of the DART `phandle` names through the
    /// domain. The first attach builds its root for the walk of that DART;
    /// another DART joins only when it walks the same tables. A DART no
    /// domain uses is reset first: it may have been off since. A stream whose flush sticks is
    /// turned off again before this returns.
    pub fn attach<T: Tables>(
        &mut self,
        at: usize,
        phandle: u32,
        sid: u8,
        t: &mut T,
    ) -> Result<(), SetError> {
        let mut d = self.domain(at)?;
        if d.failed {
            return Err(SetError::Failed);
        }
        let u = self.unit(phandle).ok_or(SetError::NoUnit)?;
        let geometry = self.units[u].geometry;
        if u32::from(sid) >= geometry.streams {
            return Err(SetError::Dart(DartError::NoStream(sid)));
        }
        let held = |(i, o): (usize, &Option<Domain>)| i != at && o.is_some_and(|o| o.holds(u, sid));
        if self.domains.iter().enumerate().any(held) {
            return Err(SetError::Held);
        }
        if !d.has_room(u) || d.space.is_some_and(|s| !s.geometry.same_walk(&geometry)) {
            return Err(SetError::OtherUnit);
        }
        let space = match d.space {
            Some(space) => space,
            None => {
                let space = Space::new(geometry, t).ok_or(SetError::NoMemory)?;
                d.space = Some(space);
                self.domains[at] = Some(d);
                space
            }
        };
        let used = self.domains.iter().flatten().any(|o| o.uses(u));
        let unit = &mut self.units[u];
        if unit.dart.is_none() || !used {
            // Once: after a reset that stuck the registers say nothing of it.
            unit.left.get_or_insert_with(|| Left::read(&unit.regs, geometry.streams));
            unit.dart = Some(Dart::reset(unit.regs).map_err(SetError::Dart)?);
        }
        let dart = unit.dart.as_mut().ok_or(SetError::NoUnit)?;
        let r = dart.attach(sid, &space);
        if matches!(r, Ok(()) | Err(DartError::FlushStuck(_))) {
            d.add(u, sid);
            self.domains[at] = Some(d);
        }
        if r.is_err() && d.holds(u, sid) {
            // One that will not go off stays with the domain, for `free`.
            let _ = self.off(at, u, sid);
        }
        r.map_err(SetError::Dart)
    }
}
