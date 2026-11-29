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

//! How many general circuits are built ahead of any stream, now that each
//! app's streams ride circuits of their own (isolation.rs). Pure, and held in
//! the proofs.

/// Unbound general circuits kept open or building ahead of any stream, so
/// the next app to ask finds one without waiting for three handshakes. More
/// are built only for a stream that waits.
pub const SPARE: usize = 2;

/// Whether a general circuit should be started now: `general` are held,
/// `spare` of them unbound, and a stream `waited` for a circuit it may ride.
pub fn build(general: usize, spare: usize, waited: bool, max: usize) -> bool {
    general < max && (waited || spare < SPARE)
}
