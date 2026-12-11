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

//! Keyed crypto primitive syscalls: X25519, HKDF-SHA256 and HMAC-SHA256,
//! with shared user copy helpers.

pub(super) mod copy;
mod ecdh;
mod hkdf;
mod hmac;

pub use ecdh::{handle_x25519_public, handle_x25519_shared};
pub use hkdf::handle_hkdf_sha256;
pub use hmac::handle_hmac_sha256;
