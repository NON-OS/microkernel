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

use super::pin::Pin;
use super::{mainnet, sepolia};
use crate::{chain::Chain, contract::Contract, CONTRACTS};

/// Where each contract lives on one chain. `None` until the project deploys it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deployment {
    pub nox_token: Option<Pin>,
    pub settlement: Option<Pin>,
    pub escrow: Option<Pin>,
    pub publisher_bond: Option<Pin>,
    pub listing_registry: Option<Pin>,
    pub proof_anchor: Option<Pin>,
    pub shield_pool: Option<Pin>,
    pub amount_policy: Option<Pin>,
    pub jury: Option<Pin>,
    pub release_registry: Option<Pin>,
    pub proof_bounty: Option<Pin>,
    pub tpm_challenge: Option<Pin>,
}

impl Deployment {
    pub const fn deployed(&self, c: Contract) -> Option<Pin> {
        match c {
            Contract::NoxToken => self.nox_token,
            Contract::Settlement => self.settlement,
            Contract::Escrow => self.escrow,
            Contract::PublisherBond => self.publisher_bond,
            Contract::ListingRegistry => self.listing_registry,
            Contract::ProofAnchor => self.proof_anchor,
            Contract::ShieldPool => self.shield_pool,
            Contract::AmountPolicy => self.amount_policy,
            Contract::Jury => self.jury,
            Contract::ReleaseRegistry => self.release_registry,
            Contract::ProofBounty => self.proof_bounty,
            Contract::TpmChallenge => self.tpm_challenge,
        }
    }

    /// Whether every deployed slot pins its code. Mainnet and the devnet
    /// hold to this when the crate builds.
    pub const fn all_read(&self) -> bool {
        let mut i = 0;
        while i < CONTRACTS.len() {
            if let Some(p) = self.deployed(CONTRACTS[i]) {
                if !p.read() {
                    return false;
                }
            }
            i += 1;
        }
        true
    }

    /// The slot that holds `address`, when one does.
    pub const fn pinned_at(&self, address: &[u8; 20]) -> Option<Pin> {
        let mut i = 0;
        while i < CONTRACTS.len() {
            if let Some(p) = self.deployed(CONTRACTS[i]) {
                if same(&p.address, address) {
                    return Some(p);
                }
            }
            i += 1;
        }
        None
    }

    pub const fn get(&self, c: Contract) -> Option<[u8; 20]> {
        match self.deployed(c) {
            Some(d) => Some(d.address),
            None => None,
        }
    }
}

const fn same(a: &[u8; 20], b: &[u8; 20]) -> bool {
    let mut i = 0;
    while i < 20 {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

pub const fn deployment(chain: Chain) -> &'static Deployment {
    match chain {
        Chain::Mainnet => &mainnet::MAINNET,
        Chain::Sepolia => &sepolia::SEPOLIA,
        #[cfg(feature = "devnet")]
        Chain::Devnet => &super::devnet::DEVNET,
    }
}
