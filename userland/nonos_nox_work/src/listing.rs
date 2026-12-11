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

//! A Listing as NoxWorkSettlement stores it, its id and the body hash its
//! LISTING Statement signs.

use nonos_marketplace_abi::Keccak;
use nonos_nox_config::LISTING_TAG;

use crate::abi::{addr_word, u128_word, u64_word, word};

/// kind: 1 app, 2 skill pack, 3 model pack, 4 service. price_model: 0 free,
/// 1 paid, 2 per use, 3 escrowed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Listing {
    pub kind: u8,
    pub price_model: u8,
    pub unit: [u8; 32],
    pub price: u128,
    pub payout: [u8; 20],
    pub content_hash: [u8; 32],
    pub claim_hash: [u8; 32],
    pub stake: u128,
    pub salt: [u8; 32],
}

impl Listing {
    /// The nine words of the tuple, in field order.
    pub fn words(&self) -> [[u8; 32]; 9] {
        [
            word(&[self.kind]),
            word(&[self.price_model]),
            self.unit,
            u128_word(self.price),
            addr_word(&self.payout),
            self.content_hash,
            self.claim_hash,
            u128_word(self.stake),
            self.salt,
        ]
    }

    /// keccak256(abi.encode(listing)): the body of the LISTING Statement.
    pub fn body(&self, k: &impl Keccak) -> [u8; 32] {
        k.keccak256(&self.words().concat())
    }

    /// keccak256(abi.encode(LISTING_TAG, chainId, settlement, machineId,
    /// contentHash, salt)).
    pub fn id(
        &self,
        k: &impl Keccak,
        chain_id: u64,
        settlement: &[u8; 20],
        machine_id: &[u8; 32],
    ) -> [u8; 32] {
        let words = [
            LISTING_TAG,
            u64_word(chain_id),
            addr_word(settlement),
            *machine_id,
            self.content_hash,
            self.salt,
        ];
        k.keccak256(&words.concat())
    }
}
