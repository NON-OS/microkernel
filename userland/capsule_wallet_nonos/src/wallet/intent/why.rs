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
 * Why a publisher call is not built from the entry. Every one is first
 * held to the checks of binding_plan: the entry sells, pays this account, and
 * names the bond of this account for its publisher key.
 */

use nonos_marketplace_abi::{Commerce, Keccak, MarketplaceEntry};

use super::super::publisher::{binding_plan, Refused};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The entry itself: not sold, another payee, not the bond of this wallet, no release.
    Entry(Refused),
    /// Below the MIN_BOND of the Bond (READ 33), or 0.
    BelowMinBond,
    /// An escrow the bond of the listing below its commerce unit_price.
    BelowUnitPrice,
    /// The typed text is not one address.
    NotAnAddress,
    /// Mixed case that is not the EIP-55 spelling of the address.
    Checksum,
    /// The zero address, which delivers nothing.
    ZeroAgent,
    /// A withdrawal requires a nonzero receiving account.
    ZeroRecipient,
    /// bondOf unlockAt is 0 or still ahead (READ 30).
    Locked,
    /// The selected contract has no credit for this account.
    NoCredit,
    /// Not https, past MAX_URL, or with a user, password or port.
    Uri,
    /// A schema 2 release, never signed under v3.
    Schema2,
    /// A work listing with no price model the settlement sells by (a
    /// subscription, or a paid listing at 0), an unknown kind, or no stake.
    Unpriced,
    /// A work sale whose commerce block names another work listing than
    /// the one this call would list.
    NotItsListing,
    /// On the work market, no bonded machine typed for the row of the release.
    NoMachine,
    /// machineOf for the typed machine is not read yet.
    MachineUnread,
    /// machineOf shows the machine not active: unknown, exiting, closed or
    /// slashed.
    MachineInactive,
    /// The operator of the machine is another account, which alone may publish.
    NotOperator,
}

impl From<Refused> for Why {
    fn from(r: Refused) -> Self {
        Why::Entry(r)
    }
}

/// The commerce of the entry once binding_plan takes it for `me`.
pub(super) fn ours<'e>(
    k: &impl Keccak,
    e: &'e MarketplaceEntry,
    me: &[u8; 20],
) -> Result<&'e Commerce, Why> {
    binding_plan(k, e, me)?;
    e.commerce.as_ref().ok_or(Why::Entry(Refused::NotSold))
}
