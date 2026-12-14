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

//! nox_probe comes up after nox_settle, in development images that carry
//! it, and waits for nox_settle to answer before it reads the chain.

#[cfg(feature = "nonos-capsule-nox-probe")]
pub(super) fn spawn() {
    use crate::userspace::capsule_nox_probe as c;
    super::boot::capsule("NOX-PROBE", "nox_probe", c::spawn_nox_probe_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-nox-probe"))]
pub(super) fn spawn() {}
