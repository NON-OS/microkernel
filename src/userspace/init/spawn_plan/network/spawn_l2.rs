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

//! `spawn_l2` starts the `net.l2` capsule through `boot::capsule` when its
//! feature is on, in the split network stack.

#[cfg(feature = "nonos-capsule-net-l2")]
pub(super) fn spawn_l2() {
    use crate::userspace::capsule_net_l2 as c;
    super::super::boot::capsule("NET-L2", "net_l2", c::spawn_net_l2_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-net-l2"))]
pub(super) fn spawn_l2() {}
