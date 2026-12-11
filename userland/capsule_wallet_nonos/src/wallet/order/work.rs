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
/*
 * A listing sold under the Work mode (nox/package/contracts/spec/
 * INSTALL-GATE.md): bought once, outright, on NoxWorkSettlement, by the
 * the BUY of meter. The bond of the commerce block id is that of the work listing.
 */

use nonos_payment_proto::BuyStart;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorkBuy {
    pub chain_id: u64,
    pub payee: [u8; 20],
    pub listing_id: [u8; 32],
    pub price: u128,
}

impl WorkBuy {
    /// BUY START: the contract refuses to charge more than `price`.
    pub fn start(&self) -> BuyStart {
        BuyStart { chain_id: self.chain_id, listing_id: self.listing_id, price: self.price }
    }
}
