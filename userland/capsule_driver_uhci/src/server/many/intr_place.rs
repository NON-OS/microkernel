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
//! Who may name a slot: the client that enabled it, as driver.xhci0
//! Where the interrupt endpoint of a client goes in the table of its controller. Pure,
//! and proven on the host (ehci_proofs::intr_place_tests).
//!
//! The table holds a few entries for the whole controller, and alloc took
//! the first free one for any request, the same endpoint again included,
//! so one client could fill it and leave the others E_BUSY
//! (NKA-2026-109). An endpoint already armed is now given its entry again,
//! and a slot holds at most PER_SLOT entries.

/// Entries the device of one slot may hold.
pub const PER_SLOT: usize = 2;

/// Where an endpoint goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Armed already, at this index.
    Have(usize),
    /// A free entry for it.
    New(usize),
}

/// The place of `slot` endpoint `ep` in a table of `len` entries, each
/// read through `at` as its (slot, endpoint); None when the slot holds
/// PER_SLOT entries already or the table is full.
pub fn place(len: usize, at: impl Fn(usize) -> Option<(u8, u8)>, slot: u8, ep: u8) -> Option<Place> {
    if let Some(i) = (0..len).find(|&i| at(i) == Some((slot, ep))) {
        return Some(Place::Have(i));
    }
    if (0..len).filter(|&i| at(i).is_some_and(|(s, _)| s == slot)).count() >= PER_SLOT {
        return None;
    }
    (0..len).find(|&i| at(i).is_none()).map(Place::New)
}
