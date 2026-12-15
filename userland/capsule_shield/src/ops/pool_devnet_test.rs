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
//! The local test chain (31337) of a development image: only a devnet
//! build reads a pool there, and only the mainnet pool at its address.

use nonos_nox_config::MAINNET_SHIELD_POOL;
use shield_pool_wallet::Pool;

use super::super::pool_node::hosts;
use super::{pinned, NOT_PINNED};

const LOCAL: u64 = 31_337;
const ON_LOCAL: Pool = Pool { chain_id: LOCAL, address: MAINNET_SHIELD_POOL.address };

#[cfg(not(feature = "devnet"))]
#[test]
fn a_release_build_reads_no_pool_on_the_local_chain() {
    assert_eq!(hosts(LOCAL), None);
    assert_eq!(pinned(&ON_LOCAL), Err(String::from(NOT_PINNED)));
}

#[cfg(feature = "devnet")]
#[test]
fn a_devnet_build_reads_the_mainnet_pool_through_its_one_node() {
    assert_eq!(LOCAL, nonos_nox_config::DEVNET);
    let node = nonos_route_link::DEVNET_RPC_HOST;
    assert_eq!(hosts(LOCAL), Some(&[node, node][..]));
    assert_eq!(pinned(&ON_LOCAL), Ok(MAINNET_SHIELD_POOL));
    let other = Pool { chain_id: LOCAL, address: [0x70; 20] };
    assert_eq!(pinned(&other), Err(String::from(NOT_PINNED)));
}
