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

//! The networks this wallet keeps an account on: Ethereum mainnet and
//! Sepolia, and in a `dev-chain` build Local dev chain as well. One address
//! serves each, since the key is the same; what differs is where a request
//! goes, which contracts the tokens live at, the chain id every signature
//! commits to, and whether the shield pool is there.
//!
//! Every request reads the network picked now, so a switch takes effect on
//! the next read, and every signature carries the picked chain id, so a
//! transaction reviewed on one network cannot be replayed on another.

use core::sync::atomic::{AtomicU8, Ordering};

#[path = "chain_hex.rs"]
mod chain_hex;
#[path = "chain_host.rs"]
mod chain_host;
#[path = "chain_nets.rs"]
mod chain_nets;
pub use chain_host::{rpc_failed, rpc_host, rpc_other};
#[cfg(feature = "dev-chain")]
pub use chain_nets::LOCAL;
pub use chain_nets::{Chain, MAINNET, SEPOLIA};

/// Every network the wallet offers, in the order Settings lists them; the
/// one picked is its place here. A build without `dev-chain`, every
/// release, has the two public networks alone.
#[cfg(not(feature = "dev-chain"))]
pub const NETWORKS: [&Chain; 2] = [&MAINNET, &SEPOLIA];
#[cfg(feature = "dev-chain")]
pub const NETWORKS: [&Chain; 3] = [&MAINNET, &SEPOLIA, &LOCAL];
/// How many networks there are, for what is kept per network.
pub const COUNT: usize = NETWORKS.len();

static PICKED: AtomicU8 = AtomicU8::new(0);

pub fn current() -> &'static Chain {
    NETWORKS.get(usize::from(picked())).copied().unwrap_or(&MAINNET)
}

/// The name of the network a chain id is, as a review says it.
pub fn named(id: u64) -> &'static str {
    NETWORKS.iter().find(|c| c.id == id).map_or("an unknown network", |c| c.name)
}

/// The place in `NETWORKS` of the network picked now.
pub fn picked() -> u8 {
    PICKED.load(Ordering::Relaxed)
}

/// Switch between mainnet and Sepolia. Returns whether anything changed.
pub fn pick(sepolia: bool) -> bool {
    pick_at(u8::from(sepolia))
}

/// Switch to the network at `at` in `NETWORKS`. Returns whether anything
/// changed; a place past the table changes nothing.
pub fn pick_at(at: u8) -> bool {
    if usize::from(at) >= COUNT {
        return false;
    }
    PICKED.swap(at, Ordering::Relaxed) != at
}

/// An RPC host as a screen may say it: the host itself on a public network,
/// and for Local dev chain its name alone, so no screen shows where the
/// boot lane sends its requests.
pub fn host_shown(host: &'static str) -> &'static str {
    #[cfg(feature = "dev-chain")]
    if LOCAL.rpcs.contains(&host) {
        return LOCAL.name;
    }
    host
}

/// The `"result":"0x..."` an `eth_chainId` answer carries for this network.
pub fn chain_id_answer() -> alloc::string::String {
    alloc::format!("\"result\":\"0x{:x}\"", current().id)
}
