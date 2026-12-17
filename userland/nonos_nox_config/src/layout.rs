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

//! Where the escrow and the listing registry keep what settle proves, as Vyper 0.4.3 lays it out
//! (`vyper -f layout`, kept in tests/fixtures/layout and held to these by
//! tests/layout.rs). A proof of the wrong slot proves nothing, so these
//! change only with the compiled contract.

/// NoxChunkEscrow `orders: HashMap[bytes32, Order]`.
pub const ESCROW_ORDERS_SLOT: u64 = 10;
/// NoxChunkEscrow `settle_ledger.credit: HashMap[address, uint256]`.
pub const ESCROW_CREDIT_SLOT: u64 = 0;
/// NoxListingRegistry `releases: HashMap[bytes32, HashMap[bytes32, Release]]`,
/// by listing id, then release id.
pub const REGISTRY_RELEASES_SLOT: u64 = 0;

/// The members of a registry Release, one slot each from its base, in the
/// order the struct declares them, which is also the order releaseOf
/// answers them in.
pub const RELEASE_MEMBERS: [&str; 4] = ["releaseHash", "bondId", "publishedAt", "withdrawn"];

/// The members of an escrow Order, one slot each from its base, in the
/// order the struct declares them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum OrderMember {
    State = 0,
    FundedAt = 1,
    DeliveredAt = 2,
    Amount = 3,
    Key = 4,
}

impl OrderMember {
    pub const ALL: [OrderMember; 5] = [
        OrderMember::State,
        OrderMember::FundedAt,
        OrderMember::DeliveredAt,
        OrderMember::Amount,
        OrderMember::Key,
    ];

    /// What the Vyper source names the member.
    pub const fn name(self) -> &'static str {
        match self {
            OrderMember::State => "state",
            OrderMember::FundedAt => "fundedAt",
            OrderMember::DeliveredAt => "deliveredAt",
            OrderMember::Amount => "amount",
            OrderMember::Key => "key",
        }
    }
}

/// NoxReleaseRegistry `claims: HashMap[bytes32, Claim]`, keyed by
/// keccak256(anchorId ‖ digest), and `windowEnd: HashMap[bytes32, uint64]`.
pub const CLAIMS_SLOT: u64 = 3;
pub const WINDOW_END_SLOT: u64 = 5;

/// The Claim members `reproduced` reads, as slots after the claim base. The
/// DynArray of attesters keeps its length in its first slot and then one
/// slot per item it can hold, so `counted` sits past all nine.
pub const CLAIM_STATE: u8 = 2;
pub const CLAIM_ATTESTERS: u8 = 7;
pub const CLAIM_COUNTED: u8 = 17;

/// registry_state: the attesters a claim needs, and the claim states that
/// can count.
pub const QUORUM: u64 = 3;
pub const MAX_ATTESTERS: u64 = 9;
pub const CLAIM_OPEN: u8 = 1;
pub const CLAIM_CHALLENGED: u8 = 2;
pub const CLAIM_UPHELD: u8 = 4;
