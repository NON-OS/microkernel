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

//! A t8110 DART page-table entries (io-pgtable-dart.c, `APPLE_DART2`):
//! the valid bit 0; the physical address bits 41:14 in bits 37:10; for a
//! page, the sub-page window 0..=0xfff in bits 63:52 and 51:40, which opens
//! the whole page, and no-read, no-write and no-cache in bits 3, 2 and 1. A
//! table entry carries its table address the same way and nothing else.

use super::geometry::PAGE;

const VALID: u64 = 1 << 0;
const NO_CACHE: u64 = 1 << 1;
const NO_WRITE: u64 = 1 << 2;
const NO_READ: u64 = 1 << 3;
const PADDR: u64 = ((1 << 38) - 1) & !((1 << 10) - 1);
const PADDR_SHIFT: u32 = 4;
const SUBPAGE_END: u64 = 0xfff << 40;
/// The widest physical address an entry holds: bits 41:0.
pub const PA_LIMIT: u64 = 1 << 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Access {
    pub read: bool,
    pub write: bool,
    pub cached: bool,
}

const fn address(pa: u64) -> Option<u64> {
    if !pa.is_multiple_of(PAGE) || pa >= PA_LIMIT {
        return None;
    }
    Some((pa >> PADDR_SHIFT) & PADDR)
}

/// A page at `pa` with `access`; None for an address no entry can hold, or
/// for a page neither readable nor writable, which would be no mapping.
pub const fn page(pa: u64, access: Access) -> Option<u64> {
    let Some(a) = address(pa) else { return None };
    if !access.read && !access.write {
        return None;
    }
    let mut e = VALID | a | SUBPAGE_END;
    if !access.read {
        e |= NO_READ;
    }
    if !access.write {
        e |= NO_WRITE;
    }
    if !access.cached {
        e |= NO_CACHE;
    }
    Some(e)
}

/// A table entry for the table at `pa`.
pub const fn table(pa: u64) -> Option<u64> {
    match address(pa) {
        Some(a) => Some(VALID | a),
        None => None,
    }
}

pub const fn valid(e: u64) -> bool {
    e & VALID != 0
}

/// The physical address an entry names.
pub const fn target(e: u64) -> u64 {
    (e & PADDR) << PADDR_SHIFT
}

pub const fn access(e: u64) -> Access {
    Access { read: e & NO_READ == 0, write: e & NO_WRITE == 0, cached: e & NO_CACHE == 0 }
}
