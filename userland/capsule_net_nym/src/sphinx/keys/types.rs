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

//! `ExpandedSharedSecret`: one hop 288 bytes of key material; `Drop` zeroes them with
//! volatile stores.

use super::super::constants::EXPANDED_SHARED_SECRET_LENGTH;

/// The key material of one hop, before it is cut into pieces.
pub struct ExpandedSharedSecret(pub(super) [u8; EXPANDED_SHARED_SECRET_LENGTH]);

impl Drop for ExpandedSharedSecret {
    fn drop(&mut self) {
        for byte in self.0.iter_mut() {
            // SAFETY: `byte` is a `&mut` element of a buffer this call holds
            // mutably, valid and unaliased; raw only so the store is volatile.
            unsafe { core::ptr::write_volatile(byte, 0) };
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}
