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

use nonos_nox_config::{address, deployed, hex20, hex32, ConfigError, Contract, CONTRACTS};
use nonos_nox_config::{PinnedCode, MAINNET, MAINNET_SHIELD_POOL, SEPOLIA, SEPOLIA_SHIELD};

#[test]
fn every_contract_carries_its_block_and_each_pool_its_chain() {
    for chain in [MAINNET, SEPOLIA] {
        for c in CONTRACTS {
            match (deployed(chain, c), address(chain, c)) {
                (Ok(d), Ok(a)) => assert_eq!(d.address, a),
                (Err(e), Err(f)) => assert_eq!(e, f),
                other => panic!("{c:?} on {chain}: {other:?}"),
            }
        }
    }
    let nox = deployed(MAINNET, Contract::NoxToken).expect("mainnet NOX");
    assert_eq!(nox.block, 25_960_151, "V3_1's block");
    assert_eq!(
        address(MAINNET, Contract::AmountPolicy),
        Err(ConfigError::NotDeployed(Contract::AmountPolicy))
    );
}

#[cfg(not(feature = "devnet"))]
#[test]
fn a_release_build_names_no_pool_on_sepolia() {
    const { assert!(!SEPOLIA_SHIELD) };
    for c in [Contract::ShieldPool, Contract::AmountPolicy] {
        assert_eq!(deployed(SEPOLIA, c), Err(ConfigError::NotDeployed(c)), "{c:?}");
    }
    for at in
        ["aee51e82965ec1ded870f3f4c248ad4addc3e1cb", "660f66ab31ca9919d9e1770fedc88ff2dd29ce59"]
    {
        assert_eq!(nonos_nox_config::pinned_at(SEPOLIA, &hex20(at)), None, "{at}");
    }
}

#[cfg(feature = "devnet")]
#[test]
fn a_development_build_still_has_the_older_pool() {
    const { assert!(SEPOLIA_SHIELD) };
    let pool = deployed(SEPOLIA, Contract::ShieldPool).expect("the Sepolia pool");
    assert_eq!(pool.address[..4], [0xae, 0xe5, 0x1e, 0x82]);
    assert_eq!(pool.block, 0, "unknown until the project pins it from its creation receipt");
    let policy = deployed(SEPOLIA, Contract::AmountPolicy).expect("the pool's policy");
    assert_eq!(policy.address[..4], [0x66, 0x0f, 0x66, 0xab]);
}

#[test]
fn the_mainnet_pool_is_the_one_pin_and_holds_its_whole_runtime() {
    let pool = deployed(MAINNET, Contract::ShieldPool).expect("the mainnet pool");
    assert_eq!(pool, MAINNET_SHIELD_POOL, "one constant names it");
    assert_eq!(pool.address, hex20("aFd32F7b0E40844257853473602F8Cb6570E21E2"));
    assert_eq!(pool.block, 26_627_829, "its first deployment transaction");
    let hash = hex32("c02f623fcf36bf36df1e2dc010e27ac8605bbe9242e35564816f2f90d49a4480");
    assert_eq!(pool.code, PinnedCode::Runtime(hash));
    assert!(pool.read() && pool.slot().is_none() && pool.code_at() == pool.address);
    assert_eq!(nonos_nox_config::pinned_at(MAINNET, &pool.address), Some(pool));
    assert_eq!(
        address(MAINNET, Contract::AmountPolicy),
        Err(ConfigError::NotDeployed(Contract::AmountPolicy)),
        "O3: no policy beside it"
    );
}
