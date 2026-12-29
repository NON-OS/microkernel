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

//! `spawn_ntp` starts the `net.ntp.client` capsule through `boot::capsule`
//! when its feature is on, beside `net.core` or the split network stack.

#[cfg(feature = "nonos-capsule-net-ntp")]
pub(super) fn spawn_ntp() {
    use crate::userspace::capsule_net_ntp as c;
    super::super::boot::capsule("NET-NTP", "net_ntp", c::spawn_net_ntp_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-net-ntp"))]
pub(super) fn spawn_ntp() {}
