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
//! The chain over the bytes of a receipt (abi/receipt_chain.md §3):
//!
//!   L0 = BLAKE3("NONOS.receipt.genesis.v1" | the 16 header bytes)
//!   Li = BLAKE3("NONOS.receipt.link.v1" | L(i-1) | link i head | body)
//!
//! L6 is the chain head, the challenge link the document of 7 is made with; L7
//! is the receipt id.

use crate::consts::{GENESIS_DOMAIN, HEAD_AFTER, LINK_DOMAIN};
use crate::error::Error;
use crate::frame::{split, Frame};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chain {
    /// L0 to L7.
    pub l: [[u8; 32]; 8],
}

pub fn genesis(header: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(GENESIS_DOMAIN);
    h.update(header);
    *h.finalize().as_bytes()
}

/// L(i) from L(i-1) and link i head and body.
pub fn step(prev: &[u8; 32], head: &[u8], body: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(LINK_DOMAIN);
    h.update(prev);
    h.update(head);
    h.update(body);
    *h.finalize().as_bytes()
}

impl Chain {
    pub fn of(f: &Frame<'_>) -> Chain {
        let mut l = [[0u8; 32]; 8];
        l[0] = genesis(f.header);
        for (i, raw) in f.links.iter().enumerate() {
            l[i + 1] = step(&l[i], raw.head, raw.body);
        }
        Chain { l }
    }

    /// The chain of a receipt or the bytes of a bundle, once they frame.
    pub fn decode(bytes: &[u8]) -> Result<Chain, Error> {
        Ok(Chain::of(&split(bytes)?))
    }

    /// L6, what link the document of 7 must have as its challenge.
    pub fn head(&self) -> [u8; 32] {
        self.l[HEAD_AFTER]
    }

    /// L7, the receipt id the Agora lists and a seal carries.
    pub fn id(&self) -> [u8; 32] {
        self.l[7]
    }
}
