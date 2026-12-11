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

//! The part of the kernel `crate::crypto` that its Argon2 source names:
//! `secure_zero`, and the `volatile_write` of the kernel from its barriers
//! file, compiled unchanged. The barriers are mounted public, as the kernel
//! has them, so the ones Argon2 does not name are part of the crate
//! surface rather than dead code.

#[path = "../../../src/crypto/util/constant_time/barriers.rs"]
pub mod barriers;

pub mod constant_time {
    pub use super::barriers::volatile_write;
    pub use crate::wipe::secure_zero;
}
