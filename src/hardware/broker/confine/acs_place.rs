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

//! Where a device's isolation walk starts, pure: at the function its DMA's
//! requester id names, which is the device itself on segment 0 and its VMD
//! for a drive behind one; a requester off segment 0 has no place. Its
//! group leaves out the claimed device and that function.
//! kernel_proofs::acs_group.

use super::acs_tree::Bdf;

/// Segment, bus, device and function of the requester id.
pub(crate) fn start((segment, bus, device, function): (u16, u8, u8, u8)) -> Option<Bdf> {
    (segment == 0).then_some((bus, device, function))
}

/// Whether the function at `at`, broker device `id`, may be a member of
/// the group of `claimed`, whose walk starts at `start`.
pub(crate) fn other(id: u64, at: Bdf, claimed: u64, start: Bdf) -> bool {
    id != claimed && at != start
}
