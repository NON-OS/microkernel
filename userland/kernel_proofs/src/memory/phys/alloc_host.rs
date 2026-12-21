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
//! The lock of the allocator as a host proof holds it (allocator/hold.rs):
//! a borrow of the map, the count of promised frames beside its state.

use super::alloc_support::Map;
use super::{allocator::Hold, types::AllocatorState};

pub(super) type Meddle<'m> = Box<dyn FnMut(usize, &mut Map) + 'm>;
/// The lock as a borrow of the map: `meddle` runs before every hold, as
/// another CPU would between two holds, and each `between` is recorded.
pub(super) struct Host<'m> {
    pub m: &'m mut Map,
    pub holds: usize,
    pub betweens: Vec<u32>,
    pub meddle: Meddle<'m>,
}

impl<'m> Host<'m> {
    pub fn new(m: &'m mut Map) -> Self {
        Host { m, holds: 0, betweens: Vec::new(), meddle: Box::new(|_, _| {}) }
    }
}

impl Hold for Host<'_> {
    fn hold<R>(&mut self, f: impl FnOnce(&mut AllocatorState) -> R) -> R {
        self.holds += 1;
        (self.meddle)(self.holds, self.m);
        f(&mut self.m.s)
    }

    fn hold_counted<R>(&mut self, f: impl FnOnce(&mut AllocatorState, &mut usize) -> R) -> R {
        self.holds += 1;
        (self.meddle)(self.holds, self.m);
        f(&mut self.m.s, &mut self.m.promised)
    }

    fn between(&mut self, stretch: u32) {
        self.betweens.push(stretch);
    }
}
