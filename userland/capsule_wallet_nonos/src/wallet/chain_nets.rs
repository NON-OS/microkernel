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

//! The networks themselves: what each one is called and where its requests
//! and contracts go. Local dev chain is compiled in only with `dev-chain`.

use super::chain_hex::{hex20, nox_of};

/// The shielded pool at tree depth 26 on a network: its address and the
/// block of its first deployment transaction, where a wallet starts reading.
pub struct PoolAt {
    pub address: [u8; 20],
    pub from_block: u64,
}

pub struct Chain {
    pub id: u64,
    /// As the status line and the review say it.
    pub name: &'static str,
    /// The JSON-RPC hosts, reached over TLS 1.3 on port 443, in the order
    /// they are tried. Each serves a batch of every call a refresh makes at
    /// `/` without a key. One that fails is left for the next, and the next
    /// is asked its chain id before anything else is read from it.
    pub rpcs: &'static [&'static str],
    pub nox: [u8; 20],
    pub usdc: [u8; 20],
    /// The NOX staking contract, on mainnet only.
    pub staking: Option<[u8; 20]>,
    /// Whether the older Shield pool of a development build runs here.
    pub shield: bool,
    /// The depth 26 pool, on the networks that have one.
    pub pool: Option<PoolAt>,
    /// Where a sent transaction is looked up; empty for a network with none.
    pub explorer: &'static str,
    /// The status line once the node answered with the chain id of this network.
    pub connected: &'static str,
}

pub const MAINNET: Chain = Chain {
    id: 1,
    name: "Ethereum mainnet",
    rpcs: &["ethereum-rpc.publicnode.com", "mainnet.gateway.tenderly.co", "rpc.mevblocker.io"],
    nox: nox_of(1),
    usdc: hex20("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"),
    staking: Some(hex20("a94d6009790ba13597a1e1b7cf4e1531ea513613")),
    shield: false,
    // The one pin of the pool (nonos_nox_config), its code held there too.
    pool: Some(PoolAt {
        address: nonos_nox_config::MAINNET_SHIELD_POOL.address,
        from_block: nonos_nox_config::MAINNET_SHIELD_POOL.block,
    }),
    explorer: "etherscan.io",
    connected: "connected to Ethereum mainnet",
};

pub const SEPOLIA: Chain = Chain {
    id: 11_155_111,
    name: "Sepolia",
    rpcs: &[
        "ethereum-sepolia-rpc.publicnode.com",
        "sepolia.gateway.tenderly.co",
        "rpc.sepolia.ethpandaops.io",
    ],
    nox: nox_of(11_155_111),
    usdc: hex20("1c7d4b196cb0c7b01d743fbc6116a902379c7238"),
    staking: None,
    /* The older pool, in a development build alone. */
    shield: nonos_nox_config::SEPOLIA_SHIELD,
    pool: None,
    explorer: "sepolia.etherscan.io",
    connected: "connected to Sepolia",
};

/// The local test chain (P5): an anvil fork of mainnet run as chain 31337,
/// as nox/vyper/tools/devnet.py brings it up, so NOX and USDC are the
/// mainnet contracts. Only a `dev-chain` build has it. Its one RPC name is
/// dialled directly at the address the boot lane forwards to the host node
/// (nonos_route_link devnet.rs, nonos-qemu --dev-chain), so no address or
/// port is written here, and the screens name the network alone
/// (`host_shown`). The pool is the mainnet pool, at its address and with
/// its code, which a fork past its block holds; the shield refuses a fork
/// without it, as it refuses any other code there.
#[cfg(feature = "dev-chain")]
pub const LOCAL: Chain = Chain {
    id: nonos_nox_config::DEVNET,
    name: "Local dev chain",
    rpcs: &[crate::wallet::net::devnet::DEVNET_RPC_HOST],
    nox: nox_of(nonos_nox_config::DEVNET),
    usdc: hex20("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"),
    staking: None,
    shield: false,
    pool: Some(PoolAt {
        address: nonos_nox_config::MAINNET_SHIELD_POOL.address,
        from_block: nonos_nox_config::MAINNET_SHIELD_POOL.block,
    }),
    explorer: "",
    connected: "connected to Local dev chain",
};
