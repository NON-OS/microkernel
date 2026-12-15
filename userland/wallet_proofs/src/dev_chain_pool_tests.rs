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

//! The pool of the Local dev chain: the mainnet pool of the depth 26 tree,
//! as a fork past its block holds it.

#[cfg(feature = "dev-chain")]
#[test]
fn the_local_dev_chain_names_the_mainnet_pool_of_its_fork() {
    let pin = nonos_nox_config::MAINNET_SHIELD_POOL;
    let pool = crate::wallet::chain::LOCAL.pool.as_ref().map(|p| (p.address, p.from_block));
    assert_eq!(pool, Some((pin.address, pin.block)));
}
