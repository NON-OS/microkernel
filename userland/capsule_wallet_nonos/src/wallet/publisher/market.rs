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
//! the PublisherBond slot (abi/NOX_WORK_V1_1.md, "Config slots"): a
//! ListingBond call sent there would reach the machine bond. So each
//! network offers the bond acts of one market. The release rows go to whichever
//! ListingRegistry is deployed; on the work market it binds each row to a
//! bonded machine, not to the bond of the entry (intent/machine.rs).

use nonos_nox_config::{address, Contract};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Market {
    /// ListingBond, ListingRegistry and ProofAnchor: bond, agent, unbond,
    /// withdrawals, and each release publish, withdraw and anchors.
    Listing,
    /// NoxMachineBond, NoxWorkSettlement and NoxJury: list a bonded machine
    /// work; the publish and withdraw of each release where `registry`
    /// (NoxListingRegistry) is deployed, and its anchors where `anchor`
    /// (NoxProofAnchor) is as well.
    Work { registry: bool, anchor: bool },
    /// Neither is deployed here.
    None,
}

/// The act rows after ROW_INTENT, in order: the bond, the agent, unbonding,
/// the withdrawal of the bond, the withdrawal of its credit, the work
/// listing, then the withdrawals of the sale and the escrow proceeds.
const LISTING_ACTS: [u8; 5] = [0, 1, 2, 3, 4];
const WORK_ACTS: [u8; 3] = [5, 6, 7];

pub fn market_of(chain_id: u64) -> Market {
    Market::serving(|c| address(chain_id, c).is_ok())
}

impl Market {
    /// The market served where `has` says which contracts are deployed.
    pub fn serving(has: impl Fn(Contract) -> bool) -> Market {
        if has(Contract::Jury) && has(Contract::Settlement) {
            let registry = has(Contract::ListingRegistry);
            Market::Work { registry, anchor: registry && has(Contract::ProofAnchor) }
        } else if has(Contract::PublisherBond) || has(Contract::ListingRegistry) {
            Market::Listing
        } else {
            Market::None
        }
    }

    /// Whether act row ROW_INTENT + `offset` is that of this market.
    pub fn offers(self, offset: u8) -> bool {
        match self {
            Market::Listing => LISTING_ACTS.contains(&offset),
            Market::Work { .. } => WORK_ACTS.contains(&offset),
            Market::None => false,
        }
    }

    /// Whether this is the work market, whose rows rest on a bonded machine.
    pub fn work(self) -> bool {
        matches!(self, Market::Work { .. })
    }

    /// Whether the publish and withdraw rows of each release apply.
    pub fn releases(self) -> bool {
        matches!(self, Market::Listing | Market::Work { registry: true, .. })
    }

    /// Whether the anchor row of each release applies.
    pub fn anchors(self) -> bool {
        matches!(self, Market::Listing | Market::Work { anchor: true, .. })
    }
}
