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

//! The rows of the Settings key list, in press order.

use nonos_nox_config::{address, Contract};

use crate::wallet::publisher::Market;

/// The rows of the key list, in press order.
pub const ROWS: [&str; 9] = [
    "Show the private key",
    "Restore from recovery words",
    "Import a private key",
    "Lock the screen",
    "The meter: its budget and channels",
    "Publish a listing: sign its binding and attests",
    "Save an encrypted backup of the words",
    "Restore from a backup file",
    "Remove this wallet from this computer",
];

pub const METER: usize = 4;
pub const PUBLISH: usize = 5;

/// Whether row `i` is on the list where `has` says which contracts are
/// pinned: the meter only where one takes what it pays, publishing only
/// where there is a market, so both come with the contracts themselves.
pub fn listed(i: usize, has: impl Fn(Contract) -> bool) -> bool {
    match i {
        METER => has(Contract::Settlement) || has(Contract::Escrow),
        PUBLISH => Market::serving(has) != Market::None,
        _ => true,
    }
}

/// The same on any network this wallet offers.
pub fn offered(i: usize) -> bool {
    crate::wallet::chain::NETWORKS.iter().any(|n| listed(i, |c| address(n.id, c).is_ok()))
}

/// The same on the network picked.
pub fn here(i: usize) -> bool {
    listed(i, |c| address(crate::wallet::chain::current().id, c).is_ok())
}
