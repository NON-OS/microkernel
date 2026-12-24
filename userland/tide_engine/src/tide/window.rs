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

//! The units a wave has started: those of this wave and, when another
//! follows, the first of the next, so a wave reads as far ahead as its
//! reach allows and never starts a unit twice.

use super::reads::start;
use super::{Prefetch, Unit};

/// Units started, counted over this wave and then the next.
pub(super) struct Window<'a> {
    pub(super) units: &'a [Unit],
    pub(super) held: &'a dyn Fn(usize) -> bool,
    /// One past the last unit started.
    pub(super) started: usize,
    /// How far the count may run: this wave, or the next as well.
    pub(super) limit: usize,
}

impl<'a> Window<'a> {
    /// Unit `j` of the count, unless it is held or past the limit.
    pub(super) fn unit(&self, j: usize) -> Option<&'a Unit> {
        let n = self.units.len();
        let i = j.checked_rem(n)?;
        let units = self.units;
        (j < self.limit && !(self.held)(i)).then(|| &units[i])
    }

    /// Starts every unit before `upto` not started yet.
    pub(super) fn upto(&mut self, io: &mut dyn Prefetch, upto: usize) {
        while self.started < upto.min(self.limit) {
            if let Some(u) = self.unit(self.started) {
                start(io, &u.ranges);
            }
            self.started += 1;
        }
    }

    /// The units of the next wave started, for it to take as they are.
    pub(super) fn into_next(self) -> usize {
        self.started.saturating_sub(self.units.len())
    }
}
