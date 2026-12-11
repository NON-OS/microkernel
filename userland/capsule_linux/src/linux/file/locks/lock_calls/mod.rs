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

//! flock and the lock-release hooks for close and exit, with `WAIT` for a parked caller.

/*
 * flock(2), and fcntl record-lock commands, on the lock table of the family.
 *
 * A lock that must wait answers `WAIT`, which the serve loop parks and
 * tries again after every call, as it does a read on an empty pipe.
 */

mod closing;
mod flock;
mod purge;

pub use closing::{closing, exiting};
pub use flock::{flock, WAIT};
pub(crate) use purge::owners_ns;
pub use purge::purge;
