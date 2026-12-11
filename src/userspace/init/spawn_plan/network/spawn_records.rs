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

/* The records probe, after net.sockets, which its first figures go through.
 * Here and not among the apps: an image with first-boot setup starts the
 * apps only once a person has finished setup, and a records boot has no
 * person at it. */
#[cfg(feature = "nonos-capsule-records")]
pub(super) fn spawn_records() {
    use crate::userspace::capsule_records as c;
    super::super::boot::capsule("RECORDS", "records", c::spawn_records_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-records"))]
pub(super) fn spawn_records() {}
