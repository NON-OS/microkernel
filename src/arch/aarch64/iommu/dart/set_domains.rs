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

//! Domains made, bound, joined and taken apart (set.rs).

use super::set::{DartSet, Domain, SetError};
use super::table::{Space, Tables};
use super::unit::{Dart, DartError, DartRegs};

impl<R: DartRegs + Copy> DartSet<R> {
    /// A fresh domain, bound to no DART yet: its slot.
    pub fn allocate(&mut self) -> Result<usize, SetError> {
        let at = self.domains.iter().position(Option::is_none).ok_or(SetError::Exhausted)?;
        self.domains[at] = Some(Domain { bound: None, streams: [0; 4] });
        Ok(at)
    }

    fn domain(&self, at: usize) -> Result<Domain, SetError> {
        self.domains.get(at).copied().flatten().ok_or(SetError::NoDomain)
    }

    /// Every stream of the domain off and flushed, then its tables freed.
    /// A stream that will not go off keeps the domain and its tables, so
    /// nothing the DART may still walk is ever reused.
    pub fn free<T: Tables>(&mut self, at: usize, t: &mut T) -> Result<(), SetError> {
        let mut d = self.domain(at)?;
        if let Some((u, space)) = d.bound {
            if let Some(dart) = self.units[u].dart.as_mut() {
                for sid in 0..=u8::MAX {
                    if !d.holds(sid) {
                        continue;
                    }
                    let gone = dart.detach(sid);
                    d.set(sid, gone.is_err());
                    self.domains[at] = Some(d);
                    gone.map_err(SetError::Dart)?;
                }
            }
            space.free_tables(t);
        }
        self.domains[at] = None;
        Ok(())
    }

    /// Translate stream `sid` of the DART `phandle` names through the
    /// domain. The first attach binds the domain to that DART and builds
    /// its root; the DART is reset when its first device attaches.
    pub fn attach<T: Tables>(
        &mut self,
        at: usize,
        phandle: u32,
        sid: u8,
        t: &mut T,
    ) -> Result<(), SetError> {
        let mut d = self.domain(at)?;
        let u = self.unit(phandle).ok_or(SetError::NoUnit)?;
        if u32::from(sid) >= self.units[u].geometry.streams {
            return Err(SetError::Dart(DartError::NoStream(sid)));
        }
        let held = |(i, o): (usize, &Option<Domain>)| {
            i != at && o.is_some_and(|o| o.bound.is_some_and(|b| b.0 == u) && o.holds(sid))
        };
        if self.domains.iter().enumerate().any(held) {
            return Err(SetError::Held);
        }
        let space = match d.bound {
            Some((bu, _)) if bu != u => return Err(SetError::OtherUnit),
            Some((_, space)) => space,
            None => {
                let space = Space::new(self.units[u].geometry, t).ok_or(SetError::NoMemory)?;
                d.bound = Some((u, space));
                self.domains[at] = Some(d);
                space
            }
        };
        let unit = &mut self.units[u];
        if unit.dart.is_none() {
            unit.dart = Some(Dart::reset(unit.regs).map_err(SetError::Dart)?);
        }
        let dart = unit.dart.as_mut().ok_or(SetError::NoUnit)?;
        // A flush that sticks comes after the stream was turned on: it is
        // those of the domain, so freeing the domain turns it off again.
        let r = dart.attach(sid, &space);
        if matches!(r, Ok(()) | Err(DartError::FlushStuck(_))) {
            d.set(sid, true);
            self.domains[at] = Some(d);
        }
        r.map_err(SetError::Dart)
    }

    /// Stop stream `sid` translating through the domain. A stream the
    /// domain does not hold changes nothing: it is another or that of no one.
    pub fn detach(&mut self, at: usize, phandle: u32, sid: u8) -> Result<(), SetError> {
        let mut d = self.domain(at)?;
        let u = self.unit(phandle).ok_or(SetError::NoUnit)?;
        if d.bound.map(|b| b.0) != Some(u) || !d.holds(sid) {
            return Ok(());
        }
        let dart = self.units[u].dart.as_mut().ok_or(SetError::NoUnit)?;
        dart.detach(sid).map_err(SetError::Dart)?;
        d.set(sid, false);
        self.domains[at] = Some(d);
        Ok(())
    }
}
