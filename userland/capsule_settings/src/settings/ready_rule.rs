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
//! When Settings reads its stored values in from the policy store. Pure, so
//! a host proof holds it.
//!
//! The first paint read them all, each field a call of its own that waits
//! for its answer, before the window had shown anything: a policy store slow
//! to answer held the first frame for many seconds, and a silent one for a
//! second. The first frame now draws with the defaults, and the values come
//! in on the next paint or tick, which repaints when they land.

/// Whether a paint or tick reads the values in now: never before the first
/// frame, and after it once the store is found, the values not yet read,
/// and a pass the store did not answer rested out.
pub fn hydrate_now(painted: bool, policy_ready: bool, hydrated: bool, due: bool) -> bool {
    painted && policy_ready && !hydrated && due
}
