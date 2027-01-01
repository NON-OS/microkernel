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

//! Streams of a domain turned off, one or all of them, and the domain taken
//! apart (set.rs). One stream that will not go off never keeps another on.

use super::set::{DartSet, SetError};
use super::table::Tables;
use super::unit::DartRegs;

impl<R: DartRegs + Copy> DartSet<R> {
    /// One stream off and flushed. Until then the domain keeps it.
    pub(super) fn off(&mut self, at: usize, u: usize, sid: u8) -> Result<(), SetError> {
        let mut d = self.domain(at)?;
        if let Some(dart) = self.units[u].dart.as_mut() {
            dart.detach(sid).map_err(SetError::Dart)?;
        }
        d.remove(u, sid);
        self.domains[at] = Some(d);
        Ok(())
    }

    /// Every stream of the domain off, on every DART: each is tried, and the
    /// first failure is the answer.
    pub(super) fn all_off(&mut self, at: usize) -> Result<(), SetError> {
        let mut answer = Ok(());
        for (u, sid) in self.domain(at)?.streams() {
            answer = answer.and(self.off(at, u, sid));
        }
        answer
    }

    /// A flush stuck: a DART may still hold what the tables no longer say,
    /// so no device of the domain makes DMA from here on. A stream that
    /// would not go off stays with the domain; `unmap` and `free` try it again.
    pub(super) fn fail(&mut self, at: usize) {
        if let Some(d) = self.domains.get_mut(at).and_then(Option::as_mut) {
            d.failed = true;
        }
        let _ = self.all_off(at);
    }

    /// Stop stream `sid` translating through the domain. A stream the
    /// domain does not hold changes nothing: it is another or that of no one.
    pub fn detach(&mut self, at: usize, phandle: u32, sid: u8) -> Result<(), SetError> {
        let u = self.unit(phandle).ok_or(SetError::NoUnit)?;
        if !self.domain(at)?.holds(u, sid) {
            return Ok(());
        }
        self.off(at, u, sid)
    }

    /// Every stream of the domain off and flushed, then its tables freed.
    /// A stream that will not go off keeps the domain and its tables, so
    /// nothing a DART may still walk is ever reused.
    pub fn free<T: Tables>(&mut self, at: usize, t: &mut T) -> Result<(), SetError> {
        self.all_off(at)?;
        if let Some(space) = self.domain(at)?.space {
            space.free_tables(t);
        }
        self.domains[at] = None;
        Ok(())
    }
}
