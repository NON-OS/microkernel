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

use super::pin::{at, Pin, PinnedCode::Unread};
use super::Deployment;
use crate::hex::hex20;

/// Whether this build has the older Shield pool on Sepolia: development
/// images alone. A release names neither the pool nor its policy, and
/// everything that would open, read or pay that pool asks this first.
pub const SEPOLIA_SHIELD: bool = cfg!(feature = "devnet");

/// `pin` in a build with that pool, nothing in any other.
const fn older(pin: Option<Pin>) -> Option<Pin> {
    if SEPOLIA_SHIELD {
        pin
    } else {
        None
    }
}

// The test token the wallet already offers on Sepolia; its block is not
// recorded (0), so no log read of it is made. The Shield pool is
// the ACTIVE pool of shield_core (pools.rs PRODUCTION). Its deploy block is 0
// until the project pins it from the creation receipt of the pool with its tx hash
// (v1.4.17): 11,817,433 was never verified, and a block too late would make
// a topic0 read miss early events. The AmountPolicy is the pool
// (L1-Shield docs/deployments.md), checked against pool.amountPolicy().
// None of the three has source in this tree, and no build tool reads
// Sepolia, so each code is Unread: wallet review refuses these addresses.
pub const SEPOLIA: Deployment = Deployment {
    nox_token: at(hex20("3e5249a65ca513d5e11260222e0d26f46b465d36"), 0, Unread),
    settlement: None,
    escrow: None,
    publisher_bond: None,
    listing_registry: None,
    proof_anchor: None,
    shield_pool: older(at(hex20("aee51e82965ec1ded870f3f4c248ad4addc3e1cb"), 0, Unread)),
    amount_policy: older(at(hex20("660f66ab31ca9919d9e1770fedc88ff2dd29ce59"), 0, Unread)),
    jury: None,
    release_registry: None,
    proof_bounty: None,
    tpm_challenge: None,
};
