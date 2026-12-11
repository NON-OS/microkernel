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
 * The transactions of the publisher, from the payee wallet: the
 * intent kinds a publisher sends, each with only the values the person
 * chose. The wallet builds the calldata here and never takes it from
 * settle or anyone else; settle INTENT only checks and quotes it.
 */

use alloc::vec::Vec;

use nonos_nox_config::Contract;
use nonos_nox_work::{BondPosture, BondRegistration, Listing, Statement};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Publisher {
    /// Kind 1: NOX approve, for exactly the amount of the flow, to one of the
    /// three marketplace contracts.
    Approve { spender: Contract, amount: u128 },
    /// Kind 2: bond NOX under the Ed25519 publisher key of the listing.
    Bond { publisher_key: [u8; 32], amount: u128 },
    /// Kind 3.
    SetDeliveryAgent { bond_id: [u8; 32], agent: [u8; 20] },
    /// Kind 4.
    RequestUnbond { bond_id: [u8; 32] },
    /// Kind 5, once UNBOND_DELAY has passed.
    WithdrawBond { bond_id: [u8; 32] },
    /// Kind 6: the publish of the registry, its uri one settle would fetch.
    Publish {
        publisher_key: [u8; 32],
        app_id_hash: [u8; 32],
        release_id: [u8; 32],
        release_hash: [u8; 32],
        bond_id: [u8; 32],
        uri: Vec<u8>,
    },
    /// Kind 7: the registry withdraw of one release.
    WithdrawRelease { listing_id: [u8; 32], release_id: [u8; 32] },
    /// Kind 8: anchor the root of a proof container for one listing.
    Anchor { anchor: [u8; 32], kind: u8, listing_id: [u8; 32] },
    /// Kind 17: NoxWorkSettlement withdraw_credit, the sale proceeds
    /// credited to this account, to it.
    WithdrawSaleCredit { to: [u8; 20] },
    /// Kind 18: NoxChunkEscrow withdrawCredit, the escrow proceeds
    /// credited to this account, to it.
    WithdrawEscrowCredit { to: [u8; 20] },
    /// Kind 19: the withdrawCredit of the Bond, to this account.
    WithdrawBondCredit { to: [u8; 20] },
    /// Kind 21: list on NoxWorkSettlement, behind the machine LISTING
    /// Statement and its keyring signature (typed-data entry 4).
    List { listing: Listing, statement: Statement, sig: [u8; 65] },
    /// Kind 27: register this machine on NoxMachineBond from the quote its
    /// kernel signed (register), with the posture the quote binds.
    Register {
        registration: BondRegistration,
        posture: BondPosture,
        quote: Vec<u8>,
        sig_r: [u8; 32],
        sig_s: [u8; 32],
        enrol_proof: Vec<[u8; 32]>,
        amount: u128,
    },
}

impl Publisher {
    pub fn kind(&self) -> u8 {
        match self {
            Publisher::Approve { .. } => 1,
            Publisher::Bond { .. } => 2,
            Publisher::SetDeliveryAgent { .. } => 3,
            Publisher::RequestUnbond { .. } => 4,
            Publisher::WithdrawBond { .. } => 5,
            Publisher::Publish { .. } => 6,
            Publisher::WithdrawRelease { .. } => 7,
            Publisher::Anchor { .. } => 8,
            Publisher::WithdrawSaleCredit { .. } => 17,
            Publisher::WithdrawEscrowCredit { .. } => 18,
            Publisher::WithdrawBondCredit { .. } => 19,
            Publisher::List { .. } => 21,
            Publisher::Register { .. } => 27,
        }
    }
}
