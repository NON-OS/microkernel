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

//! Which remapping a message interrupt is asked of on a machine with AMD
//! units. Pure, so the host proofs hold it.

/// Which remapping a message is asked of on a machine whose AMD units are
/// or are not in service.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AmdRoute {
    /// AMD's units remap: an entry in the device's own table.
    Remap,
    /// AMD's units are in service and remap nothing: every message refused,
    /// since their device table refuses a compatibility one as well.
    Refuse,
    /// No AMD unit in service: VT-d's remapping, when built, decides.
    Elsewhere,
}

pub(crate) const fn amd_route(enforcing: bool, remapping: bool) -> AmdRoute {
    match (enforcing, remapping) {
        (true, true) => AmdRoute::Remap,
        (true, false) => AmdRoute::Refuse,
        (false, _) => AmdRoute::Elsewhere,
    }
}
