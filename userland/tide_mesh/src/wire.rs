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

//! The four messages of a pairing: a kind, a round, a body of a fixed
//! length. The hello carries the encapsulation key, the reply the
//! ciphertext; a commit and an open each carry 32 bytes, once per digit.

use alloc::vec::Vec;

use crate::MeshError;

pub const HELLO: u8 = 1;
pub const REPLY: u8 = 2;
pub const COMMIT: u8 = 3;
pub const OPEN: u8 = 4;

pub fn message(kind: u8, round: u8, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len());
    out.extend_from_slice(&[kind, round]);
    out.extend_from_slice(body);
    out
}

/// The body of `msg`, when it is the message whose turn it is.
pub fn read<const N: usize>(msg: &[u8], kind: u8, round: u8) -> Result<[u8; N], MeshError> {
    match msg.split_first_chunk::<2>() {
        Some((head, body)) if *head == [kind, round] => {
            body.try_into().map_err(|_| MeshError::Order)
        }
        _ => Err(MeshError::Order),
    }
}
