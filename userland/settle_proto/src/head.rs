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
//! OP_HEAD. Request: chain_id u64 LE. Reply: number u64 LE | hash[32] of
//! the block HEAD_DEPTH below the host newest, settled enough that every
//! host has it. A machine registering on NoxMachineBond names that block
//! as its refBlock, so its quote nonce folds the hash the contract reads by
//! blockhash() (nonos_nox_work::Registration::quote_nonce).

/// How far below the newest block the answer is.
pub const HEAD_DEPTH: u64 = 3;
pub const HEAD_LEN: usize = 8 + 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Head {
    pub number: u64,
    pub hash: [u8; 32],
}

impl Head {
    pub fn encode(&self) -> [u8; HEAD_LEN] {
        let mut out = [0u8; HEAD_LEN];
        out[..8].copy_from_slice(&self.number.to_le_bytes());
        out[8..].copy_from_slice(&self.hash);
        out
    }

    /// Exactly HEAD_LEN bytes, else None.
    pub fn parse(b: &[u8]) -> Option<Head> {
        let b: &[u8; HEAD_LEN] = b.try_into().ok()?;
        let number = u64::from_le_bytes(b[..8].try_into().ok()?);
        Some(Head { number, hash: b[8..].try_into().ok()? })
    }
}
