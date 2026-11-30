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

//! Spans of a guest's address space its supervisor granted without backing
//! them. A page of one gets a zeroed frame the first time the guest or its
//! supervisor touches it (fill.rs), as Linux backs anonymous memory, so a
//! guest no longer waits for every page of a large mapping to be zeroed up
//! front; a pin backs its pages first (peer_pin.rs). A page outside every
//! span is never filled (demand_refuse.rs): a guest still holds exactly the
//! memory it was given. The table is reached under the guest's peer lock,
//! so a fill and an unmap are one step or the other, never interleaved.

mod fill;
mod protect;
mod spans;

use alloc::collections::BTreeMap;
use spin::Mutex;

pub use fill::fault;
pub(super) use fill::resolve;
pub(super) use protect::protect;
use spans::Spans;

/// The MkPeerMap protection bit asking for a span backed page by page.
pub(super) const LAZY: u64 = 1 << 3;

static TABLE: Mutex<BTreeMap<u32, Spans>> = Mutex::new(BTreeMap::new());

/// `[at, end)` of `asid` is granted with `prot`; false when the table is
/// full, and the caller backs the span as before.
pub(super) fn mark(asid: u32, at: u64, end: u64, prot: u64) -> bool {
    TABLE.lock().entry(asid).or_default().add(at, end, prot)
}

/// `[at, end)` of `asid` is granted no more.
pub(super) fn unmark(asid: u32, at: u64, end: u64) {
    if let Some(s) = TABLE.lock().get_mut(&asid) {
        s.cut(at, end, None);
    }
}

/// `[at, end)` of `asid`, where granted, now has `prot`.
pub(super) fn reprotect(asid: u32, at: u64, end: u64, prot: u64) {
    if let Some(s) = TABLE.lock().get_mut(&asid) {
        s.cut(at, end, Some(prot));
    }
}

/// The protection a span gives `va` of `asid`, if one covers it.
pub(super) fn covering(asid: u32, va: u64) -> Option<u64> {
    TABLE.lock().get(&asid)?.covers(va)
}

/// `asid` is released; nothing of it is granted any more.
pub(super) fn forget(asid: u32) {
    TABLE.lock().remove(&asid);
}
