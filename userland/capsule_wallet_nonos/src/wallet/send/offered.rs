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
//! How the payment screens write amounts.
//! Whether an asset can be paid on a network. NOX is offered only where
//! the wallet holds the pinned code of its token: review refuses a token
//! whose code it does not hold (act::review_gate), so on Sepolia NOX is
//! refused when it is picked and before Review, never after.

use nonos_nox_config::pinned_at;

use super::ASSET_NOX;

pub const NOT_OFFERED: &str = "NOX is not offered on this network: the wallet holds no \
                               pinned code of its token here, so a payment of it would be \
                               refused. Pick ETH or USDC.";

/// Whether `asset` may be paid on `chain_id`, whose NOX token is `nox`.
pub fn offered(chain_id: u64, nox: &[u8; 20], asset: u8) -> bool {
    asset != ASSET_NOX || pinned_at(chain_id, nox).is_none_or(|pin| pin.read())
}

/// The same on the network picked now.
pub fn offered_here(asset: u8) -> bool {
    let chain = crate::wallet::chain::current();
    offered(chain.id, &chain.nox, asset)
}
