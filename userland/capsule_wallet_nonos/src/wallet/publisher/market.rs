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
//! Which market the contracts of a network serve a publisher, and so which
//! acts the publish screen offers. A work deployment puts NoxMachineBond in
//! the PublisherBond slot and has no ListingRegistry
//! (abi/NOX_WORK_V1_1.md, "Config slots"): a ListingBond call sent there
//! would reach the machine bond. So each network offers the acts of one market.

use nonos_nox_config::{address, Contract};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Market {
    /// ListingBond, ListingRegistry and ProofAnchor: bond, agent, unbond,
    /// withdrawals, and each release publish, withdraw and anchors.
    Listing,
    /// NoxMachineBond, NoxWorkSettlement and NoxJury: list a bonded machine
    /// work.
    Work,
    /// Neither is deployed here.
    None,
}

/// The act rows after ROW_INTENT, in order: the bond, the agent, unbonding,
/// the withdrawal of the bond, the withdrawal of the credit, then the work listing.
const LISTING_ACTS: [u8; 5] = [0, 1, 2, 3, 4];
const WORK_ACTS: [u8; 1] = [5];

pub fn market_of(chain_id: u64) -> Market {
    let has = |c: Contract| address(chain_id, c).is_ok();
    if has(Contract::Jury) && has(Contract::Settlement) {
        Market::Work
    } else if has(Contract::PublisherBond) || has(Contract::ListingRegistry) {
        Market::Listing
    } else {
        Market::None
    }
}

impl Market {
    /// Whether act row ROW_INTENT + `offset` is that of this market.
    pub fn offers(self, offset: u8) -> bool {
        match self {
            Market::Listing => LISTING_ACTS.contains(&offset),
            Market::Work => WORK_ACTS.contains(&offset),
            Market::None => false,
        }
    }

    /// Whether each release publish, withdraw and anchor rows apply.
    pub fn releases(self) -> bool {
        self == Market::Listing
    }
}
