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

//! The part of the kernel `crate::crypto` that the P-256 sources this
//! crate compiles (p256/mod.rs) name: their wipes store through
//! `constant_time::volatile_write`. The barriers file of the kernel is
//! compiled unchanged, so a wipe here is the wipe of the kernel.

/// The barriers file of the kernel, whole: public, as it is in the kernel.
#[path = "../../../src/crypto/util/constant_time/barriers.rs"]
pub mod barriers;

pub(crate) mod constant_time {
    pub(crate) use super::barriers::volatile_write;
}
