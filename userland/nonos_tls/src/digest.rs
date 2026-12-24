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

//! The hash of a connection, which its cipher suite names (RFC 8446
//! appendix B.4): SHA-384 for TLS_AES_256_GCM_SHA384, SHA-256 for the
//! others. Every transcript hash, secret and Finished of the key schedule
//! is that hash's length, and is held here at the longest, 48 bytes, with
//! its length beside it.

use super::constants::SUITE_AES256_GCM_SHA384;

/// The longest hash a suite names, SHA-384's.
pub const MAX: usize = 48;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hash {
    Sha256,
    Sha384,
}

impl Hash {
    /// The hash `suite` names.
    pub fn of(suite: u16) -> Self {
        if suite == SUITE_AES256_GCM_SHA384 {
            Hash::Sha384
        } else {
            Hash::Sha256
        }
    }

    /// Its output length in bytes.
    pub fn out_len(self) -> usize {
        match self {
            Hash::Sha256 => 32,
            Hash::Sha384 => 48,
        }
    }

    /// The hash of no bytes at all, which the key schedule's "derived"
    /// steps take as their context.
    pub fn empty(self) -> Digest {
        let mut d = Digest::zero(self);
        match self {
            Hash::Sha256 => d.bytes_mut().copy_from_slice(&EMPTY_SHA256),
            Hash::Sha384 => d.bytes_mut().copy_from_slice(&EMPTY_SHA384),
        }
        d
    }
}

/// A hash or a secret of the connection's hash's length, wiped when dropped.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Digest {
    bytes: [u8; MAX],
    len: usize,
}

impl Digest {
    /// `hash`'s length of zeroes, to be written into.
    pub fn zero(hash: Hash) -> Self {
        Digest { bytes: [0u8; MAX], len: hash.out_len() }
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.bytes[..self.len]
    }
}

impl core::ops::Deref for Digest {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl Drop for Digest {
    fn drop(&mut self) {
        super::traffic_keys::wipe(&mut self.bytes);
    }
}

const EMPTY_SHA256: [u8; 32] = [
    0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24,
    0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55,
];

const EMPTY_SHA384: [u8; 48] = [
    0x38, 0xb0, 0x60, 0xa7, 0x51, 0xac, 0x96, 0x38, 0x4c, 0xd9, 0x32, 0x7e, 0xb1, 0xb1, 0xe3, 0x6a,
    0x21, 0xfd, 0xb7, 0x11, 0x14, 0xbe, 0x07, 0x43, 0x4c, 0x0c, 0xc7, 0xbf, 0x63, 0xf6, 0xe1, 0xda,
    0x27, 0x4e, 0xde, 0xbf, 0xe7, 0x6f, 0x65, 0xfb, 0xd5, 0x1a, 0xd2, 0xf1, 0x48, 0x98, 0xb9, 0x5b,
];
