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

//! The time constants of Escrow. The OS compares the contract MAX_DELIVERY() and DISPUTE_WINDOW()
//! with these at start.

const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;

/// The latest a deliveryDeadline may be after the order is written.
pub const MAX_DELIVERY: u64 = 7 * DAY;
/// How long after delivery a buyer may dispute.
pub const DISPUTE_WINDOW: u64 = 3 * DAY;
/// The agent of the seller delivers only with at least this much time left.
pub const DELIVER_MARGIN: u64 = HOUR;
/// The least deliveryDeadline the buyer writes, after ORDER_NEW: a fresh
/// Shield note ripens in about 6 hours, and the seller still needs its time
/// (v1.4.17).
pub const ORDER_MIN_LEAD: u64 = 24 * HOUR;
/// The least UNBOND_DELAY a Listing market bond needs: every order funded
/// before an unbond request ends inside it. NoxMachineBond has no unbond
/// delay to compare it with, so settle reads none.
pub const UNBOND_DELAY_MIN: u64 = MAX_DELIVERY + DISPUTE_WINDOW + DAY;

/// keccak256 of the NoxDepositForwarder clone creation code on `chain_id`,
/// as depositAddress(orderId) needs it: the FORWARDER_INITCODE_HASH() of the
/// escrow there, generated into escrow_pins.rs from the compiled set by
/// nox/vyper/tools/escrow_pins.py. Pinned for the devnet only (a `devnet`
/// build); None on every other chain until the set is deployed there, and
/// ORDER_NEW refuses.
pub const fn forwarder_initcode_hash(chain_id: u64) -> Option<[u8; 32]> {
    match chain_id {
        #[cfg(feature = "devnet")]
        crate::chain::DEVNET => Some(crate::escrow_pins::DEVNET),
        _ => None,
    }
}
