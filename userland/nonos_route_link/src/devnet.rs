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

//! The RPC of the local test chain (P5): one fixed name, under the reserved .test
//! domain, dialled directly at the address the boot lane gives the chain on
//! the QEMU user network. Only a `devnet` build compiles this in, and only
//! development images are built so; every other name is left as it was.

/// The one name the RPC of the local chain answers to; its certificate names it.
pub const DEVNET_RPC_HOST: &str = "rpc.devnet.nonos.test";
/// Where that name is dialled, a private address on the QEMU user network.
/// Nothing answers there unless the boot lane forwards it: nonos-qemu
/// --dev-chain (tools/nonos_qemu/dev_chain.py) carries each connection to
/// port 443 here to the local node on the host, at the port the lane names.
pub const DEVNET_RPC_AT: &str = "10.0.2.100";
/// The port that name is dialled at, the one port the boot lane forwards.
pub const DEVNET_RPC_PORT: u16 = 443;

/// Whether `host` is exactly the RPC name of the local chain.
pub fn is_devnet_rpc(host: &str) -> bool {
    host == DEVNET_RPC_HOST
}

/// The address a direct connection to `host` dials.
pub fn dial_at(host: &str) -> &str {
    if is_devnet_rpc(host) {
        DEVNET_RPC_AT
    } else {
        host
    }
}

/// Whether a stream to `ip` and `port` is one to the RPC of the local chain.
/// A client dials that name directly whatever network was chosen
/// (rpc_route.rs), so net.sockets lets exactly this address and port leave
/// directly too; a devnet build of it alone asks.
pub fn is_devnet_rpc_at(ip: [u8; 4], port: u16) -> bool {
    let at = DEVNET_RPC_AT.split('.').map(|o| o.parse::<u8>().ok());
    port == DEVNET_RPC_PORT && at.eq(ip.iter().map(|b| Some(*b)))
}
