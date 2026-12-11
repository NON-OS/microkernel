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
//! The address of a city on the mixnet: the identity key of its Nym client, the key
//! messages to it are sealed to, and the gateway it is reached through.
//! There is no account: a peer is known by the SHA-256 of these 96 bytes,
//! and an address is passed between people as 192 hex digits.

use alloc::string::String;

use nonos_hash::sha256;

pub const ADDRESS_LEN: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address {
    pub identity: [u8; 32],
    pub encryption: [u8; 32],
    pub gateway: [u8; 32],
}

impl Address {
    pub fn bytes(&self) -> [u8; ADDRESS_LEN] {
        let mut out = [0u8; ADDRESS_LEN];
        out[..32].copy_from_slice(&self.identity);
        out[32..64].copy_from_slice(&self.encryption);
        out[64..].copy_from_slice(&self.gateway);
        out
    }

    pub fn from_bytes(b: &[u8]) -> Option<Address> {
        let b: &[u8; ADDRESS_LEN] = b.try_into().ok()?;
        let part = |at: usize| {
            let mut k = [0u8; 32];
            k.copy_from_slice(&b[at..at + 32]);
            k
        };
        Some(Address { identity: part(0), encryption: part(32), gateway: part(64) })
    }

    /// What the city calls this peer: the SHA-256 of its address.
    pub fn peer(&self) -> [u8; 32] {
        sha256(&self.bytes())
    }

    pub fn to_hex(&self) -> String {
        let digit = |n: u8| char::from(if n < 10 { b'0' + n } else { b'a' + n - 10 });
        self.bytes().iter().flat_map(|b| [digit(b >> 4), digit(b & 0xF)]).collect()
    }

    /// Reads 192 hex digits, ignoring spaces and line breaks a person may
    /// have pasted in.
    pub fn from_hex(text: &str) -> Option<Address> {
        let digits: alloc::vec::Vec<u8> =
            text.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
        if digits.len() != ADDRESS_LEN * 2 {
            return None;
        }
        let nibble = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
        let mut out = [0u8; ADDRESS_LEN];
        for (i, b) in out.iter_mut().enumerate() {
            *b = nibble(digits[i * 2])? << 4 | nibble(digits[i * 2 + 1])?;
        }
        Address::from_bytes(&out)
    }
}
