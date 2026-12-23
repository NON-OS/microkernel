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

//! The wallet's encrypted backup: a file that holds the recovery words and
//! opens with a password the person chose, on any machine.
//!
//! Each save draws a fresh 32-byte salt. Argon2id of the password under it,
//! with this use named as its associated data, gives a key for that file
//! alone, so the one nonce of ChaCha20-Poly1305 is used once with it. The
//! header (magic, version, Argon2 memory, passes and lanes, salt, account
//! fingerprint, length) is the AEAD's associated data: none of it can be
//! changed without the file failing to open. On opening, cost parameters
//! outside fixed bounds are refused before any work is done.

#![no_std]

extern crate alloc;

mod accents;
pub mod disk;
pub mod format;
pub mod job;
pub mod normal;
pub mod password;
pub mod phrase;
pub mod seal;
pub mod wire;

pub use format::{Header, Refused, HEADER_LEN};
pub use seal::{open, seal, PARAMS};

#[cfg(test)]
mod tests;
