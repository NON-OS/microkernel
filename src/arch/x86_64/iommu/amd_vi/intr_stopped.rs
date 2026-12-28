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
//! Whether the interrupts of every requester id a claim carries are stopped
//! at the unit while nothing is remapped (intr_usable.rs): the function's own,
//! its isolation group's and the aliases its DMA and messages go under.
//! Bring-up writes every entry aborting them all and a domain move keeps
//! that half (dte.rs), so such a claim goes ahead with its DMA translated and
//! no message reaching a CPU; its driver binds none and polls or takes its line.

use crate::arch::x86_64::iommu::unit::fault::bdf_text;

/// How a requester id is written: `bb:dd.f`.
pub type Bdf = [u8; 7];

/// What the units say of a claim's requester ids.
pub enum AtUnit {
    /// Units in service and remapping nothing: every entry stops them all.
    Stopped,
    /// The entry of the id so written, `bb:dd.f`, lets a message through.
    Passes(Bdf),
    /// The entry of the id so written could not be read.
    Unread(Bdf),
    /// No unit in service, or one remapping: not this rule's to say.
    Elsewhere,
}

pub fn hold(ids: &[u16]) -> AtUnit {
    if !super::units::is_enforcing() || super::intr::is_remapping() {
        return AtUnit::Elsewhere;
    }
    let entry = |id| super::devtab::read_dte(id).ok().map(|e: super::dte::Dte| (e[1], e[2]));
    match super::intr_open::first_open(ids, entry) {
        None => AtUnit::Stopped,
        Some((id, true)) => AtUnit::Passes(bdf_text(id)),
        Some((id, false)) => AtUnit::Unread(bdf_text(id)),
    }
}
