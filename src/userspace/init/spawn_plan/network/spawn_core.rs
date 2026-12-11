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

//! `spawn_core` starts the `net.core` network capsule through
//! `boot::capsule` when its feature is on.

#[cfg(feature = "nonos-capsule-net-core")]
pub(super) fn spawn_core() {
    use crate::userspace::capsule_net_core as c;
    super::super::boot::capsule("NET-CORE", "net_core", c::spawn_net_core_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-net-core"))]
pub(super) fn spawn_core() {}
