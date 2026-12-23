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

//! Only the pinned pool opens, and a read or a call is made only once the
//! hosts are of its chain and hold its pinned runtime.

use nonos_nox_config::{MAINNET_SHIELD_POOL, SEPOLIA};
use shield_pool_wallet::Pool;
use shield_wire::unhex;

use super::super::pool_fake_test::fake;
use super::{guard, pinned, NOT_PINNED, NOT_THE_CODE, OTHER_CHAIN};

const POOL: Pool = Pool { chain_id: 1, address: MAINNET_SHIELD_POOL.address };

#[test]
fn only_the_pool_the_config_pins_opens() {
    assert_eq!(pinned(&POOL), Ok(MAINNET_SHIELD_POOL));
    let other = Pool { chain_id: 1, address: [0x70; 20] };
    let older = unhex("0xaee51e82965ec1ded870f3f4c248ad4addc3e1cb").expect("an address");
    let unread = Pool { chain_id: SEPOLIA, address: older.try_into().expect("20 bytes") };
    let elsewhere = Pool { chain_id: 5, address: POOL.address };
    for pool in [other, unread, elsewhere, Pool { chain_id: SEPOLIA, ..POOL }] {
        assert_eq!(pinned(&pool), Err(String::from(NOT_PINNED)), "{pool:?}");
        let mut node = fake(|_, _| unreachable!("nothing is asked of an unpinned pool"));
        assert_eq!(guard(&mut node, &pool), Err(String::from(NOT_PINNED)));
    }
}

#[test]
fn hosts_of_another_chain_are_refused_before_the_code_is_asked() {
    for chain in ["\"0xaa36a7\"", "\"0x\"", "null"] {
        let mut node = fake(|_, _| String::from(chain));
        assert_eq!(guard(&mut node, &POOL), Err(String::from(OTHER_CHAIN)), "{chain}");
        assert_eq!(node.asked.len(), 1);
        assert_eq!(node.asked[0].0, "eth_chainId");
    }
}

#[test]
fn code_that_is_not_the_pinned_runtime_is_refused() {
    for code in ["\"0x6000\"", "\"0x\"", "\"0x600\"", "null"] {
        let mut node = fake(|method, _| match method {
            "eth_chainId" => String::from("\"0x1\""),
            _ => String::from(code),
        });
        assert_eq!(guard(&mut node, &POOL), Err(String::from(NOT_THE_CODE)), "{code}");
        let methods: Vec<&str> = node.asked.iter().map(|(m, _)| m.as_str()).collect();
        assert_eq!(methods, ["eth_chainId", "eth_getCode"]);
    }
}
