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
//! The wait for a service that init starts after this capsule. init starts
//! the reaper beside `spawn_proof`, before the desktop services and so
//! before the installer: asked once at start, the installer is not there
//! yet. Kept free of the system calls, so the proofs of the stage books
//! run it on the host with a clock of their own.

/// The first answer of `probe`, asked again every `poll_ms` of `idle`
/// until `bound_ms` have passed on `now`; None only once the bound passed.
pub fn within<T>(
    bound_ms: u64,
    poll_ms: u64,
    mut now: impl FnMut() -> u64,
    mut idle: impl FnMut(u64),
    mut probe: impl FnMut() -> Option<T>,
) -> Option<T> {
    let until = now().saturating_add(bound_ms);
    loop {
        if let Some(found) = probe() {
            return Some(found);
        }
        if now() >= until {
            return None;
        }
        idle(poll_ms);
    }
}
