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
//! What this meter bought outright on NoxWorkSettlement, one row per
//! (chain, listing): the order BUY CONFIRM kept. The market install gate
//! asks for it by OWNED and reads the order itself from the chain.

use alloc::vec::Vec;

/// chain_id u64 LE | listing_id[32] | order_id[32].
pub const OWNED_LEN: usize = 8 + 32 + 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Owned {
    pub chain_id: u64,
    pub listing_id: [u8; 32],
    pub order_id: [u8; 32],
}

impl Owned {
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.chain_id.to_le_bytes());
        out.extend_from_slice(&self.listing_id);
        out.extend_from_slice(&self.order_id);
    }

    /// None for any length but OWNED_LEN, or a chain id of zero.
    pub fn decode(b: &[u8]) -> Option<Owned> {
        if b.len() != OWNED_LEN {
            return None;
        }
        let chain_id = u64::from_le_bytes(b[..8].try_into().ok()?);
        let listing_id = b[8..40].try_into().ok()?;
        let order_id = b[40..].try_into().ok()?;
        (chain_id != 0).then_some(Owned { chain_id, listing_id, order_id })
    }
}

/// The row for this chain and listing.
pub fn owned_of(all: &[Owned], chain_id: u64, listing_id: &[u8; 32]) -> Option<Owned> {
    all.iter().find(|o| o.chain_id == chain_id && o.listing_id == *listing_id).copied()
}

/// `all` with `o` in place of any row for its chain and listing: a later
/// purchase of the same listing is the one kept. None when `max` rows
/// are already kept for other listings.
pub fn with_owned(all: &[Owned], o: Owned, max: usize) -> Option<Vec<Owned>> {
    let mut next: Vec<Owned> = all
        .iter()
        .filter(|x| x.chain_id != o.chain_id || x.listing_id != o.listing_id)
        .copied()
        .collect();
    if next.len() >= max {
        return None;
    }
    next.push(o);
    Some(next)
}
