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

// The rest of `security`, included into it: the key store, and the memory
// sanitizer canary and erase passes (the scrub routine stands in).

#[path = "../../../src/security/crypto"]
pub mod crypto {
    pub mod key_management;
}

#[path = "../../../src/security/hardening"]
pub mod hardening {
    pub mod memory_sanitization {
        pub mod canary;
        pub mod erase;
        mod primitives;
        pub mod state;
        pub mod types;
        pub mod zero;
        pub use crate::stand_in::scrub_asm;

        /// The pass of the shutdown wipe, which brings its own seed.
        pub fn erase_with(buf: &mut [u8], seed: u64) -> usize {
            // SAFETY: the pointer and the length are those of `buf`, borrowed
            // for writing across the call.
            unsafe { erase::erase_seeded(buf.as_mut_ptr(), buf.len(), seed) }
        }
    }
}
