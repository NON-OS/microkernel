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
 * A purchase is bought on the network the wallet is on, or not at all:
 * one the store named on another network is refused before the market is
 * read, with the network to pick, since every read, signature and send of
 * the order goes to the network picked now.
 */

use crate::wallet::chain::{MAINNET, SEPOLIA};

const ON_MAINNET: &str =
    "This app is sold on Ethereum mainnet: pick Ethereum mainnet in the wallet, then buy again.";
const ON_SEPOLIA: &str = "This app is sold on Sepolia: pick Sepolia in the wallet, then buy again.";
#[cfg(feature = "dev-chain")]
const ON_LOCAL: &str =
    "This app is sold on Local dev chain: pick Local dev chain in the wallet, then buy again.";
const ON_UNKNOWN: &str =
    "This app is sold on a network this wallet does not offer; nothing was bought.";

const PURCHASE_OPEN: &str =
    "A purchase is open in the wallet: buy or cancel it, then switch networks.";

/// What a switch of network does to the purchase waiting, given whether it
/// is still being read and whether its terms read: refused while either,
/// since its order runs on the network it was named on; else true, the
/// purchase already refused is dropped, to be bought again on the new one.
pub fn on_switch(waiting: Option<(bool, bool)>) -> Result<bool, &'static str> {
    match waiting {
        None => Ok(false),
        Some((reading, readable)) if reading || readable => Err(PURCHASE_OPEN),
        Some(_) => Ok(true),
    }
}

/// Whether a purchase named on `named` may be read while the wallet is on `here`.
pub fn on_network(named: u64, here: u64) -> Result<(), &'static str> {
    if named == here {
        return Ok(());
    }
    Err(match named {
        n if n == MAINNET.id => ON_MAINNET,
        n if n == SEPOLIA.id => ON_SEPOLIA,
        #[cfg(feature = "dev-chain")]
        n if n == crate::wallet::chain::LOCAL.id => ON_LOCAL,
        _ => ON_UNKNOWN,
    })
}
