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

//! ChaCha20-Poly1305 AEAD (RFC 8439): the ChaCha20 core and block,
//! Poly1305 and the AEAD encrypt and decrypt, by copy and in place.

mod aead;
mod chacha20;
mod chacha_core;
mod poly1305;

pub use aead::{aead_decrypt, aead_decrypt_in_place, aead_encrypt, aead_encrypt_in_place};
pub use chacha20::{chacha20_block, CHACHA20_BLOCK_SIZE};
pub use poly1305::poly1305_mac;
