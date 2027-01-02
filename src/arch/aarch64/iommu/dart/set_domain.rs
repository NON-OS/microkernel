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

//! One translation domain of the set (set.rs): one set of tables, and the
//! streams that walk it, on one DART or on several.

use super::table::Space;

/// DARTs one domain serves: a USB controller sits behind two, and one
/// capsule may hold both controllers of a Mac.
pub const MAX_UNITS: usize = 4;

/// The streams of one DART attached to a domain, one bit each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reach {
    pub(super) unit: usize,
    streams: [u64; 4],
}

impl Reach {
    fn holds(&self, sid: u8) -> bool {
        self.streams[usize::from(sid / 64)] & (1 << (sid % 64)) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Domain {
    /// Its tables, from its first attach on.
    pub(super) space: Option<Space>,
    /// The DARTs with a stream attached to it.
    pub(super) reach: [Option<Reach>; MAX_UNITS],
    /// A flush stuck under it: its streams are off, and it takes no more
    /// devices or maps.
    pub(super) failed: bool,
}

impl Domain {
    pub(super) const EMPTY: Self = Domain { space: None, reach: [None; MAX_UNITS], failed: false };

    pub(super) fn holds(&self, unit: usize, sid: u8) -> bool {
        self.reach.iter().flatten().any(|r| r.unit == unit && r.holds(sid))
    }

    /// Whether any stream of `unit` is attached to the domain.
    pub(super) fn uses(&self, unit: usize) -> bool {
        self.reach.iter().flatten().any(|r| r.unit == unit)
    }

    /// Whether a stream of `unit` has a place in the domain.
    pub(super) fn has_room(&self, unit: usize) -> bool {
        self.reach.iter().any(|r| r.is_none_or(|r| r.unit == unit))
    }

    /// Every stream attached to the domain, with its DART.
    pub(super) fn streams(&self) -> impl Iterator<Item = (usize, u8)> {
        let reach = self.reach;
        reach.into_iter().flatten().flat_map(|r| {
            (0..=u8::MAX).filter(move |&sid| r.holds(sid)).map(move |sid| (r.unit, sid))
        })
    }

    pub(super) fn add(&mut self, unit: usize, sid: u8) {
        let named = self.reach.iter().position(|r| r.is_some_and(|r| r.unit == unit));
        let Some(at) = named.or_else(|| self.reach.iter().position(Option::is_none)) else {
            return;
        };
        let r = self.reach[at].get_or_insert(Reach { unit, streams: [0; 4] });
        r.streams[usize::from(sid / 64)] |= 1 << (sid % 64);
    }

    /// The stream out; a DART with none left gives its place back.
    pub(super) fn remove(&mut self, unit: usize, sid: u8) {
        for slot in &mut self.reach {
            let Some(r) = slot.as_mut().filter(|r| r.unit == unit) else { continue };
            r.streams[usize::from(sid / 64)] &= !(1 << (sid % 64));
            if r.streams == [0; 4] {
                *slot = None;
            }
        }
    }
}
