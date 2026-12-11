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

//! The local test chain (P5) exists only in a `devnet` build: anywhere else
//! 31337 is an unknown chain, and nothing signs for it.

use nonos_nox_config::{address, Chain, ConfigError};

const LOCAL: u64 = 31_337;

#[cfg(not(feature = "devnet"))]
#[test]
fn a_release_build_knows_no_local_chain() {
    assert_eq!(Chain::from_id(LOCAL), None);
    assert_eq!(
        address(LOCAL, nonos_nox_config::Contract::NoxToken),
        Err(ConfigError::UnknownChain(LOCAL))
    );
}

#[cfg(feature = "devnet")]
#[test]
fn a_devnet_build_knows_it_and_the_work_contracts_there() {
    use nonos_nox_config::{deployed, Contract};
    assert_eq!(nonos_nox_config::DEVNET, LOCAL);
    assert_eq!(Chain::from_id(LOCAL), Some(Chain::Devnet));
    assert_eq!(Chain::Devnet.id(), LOCAL);
    assert_eq!(
        Chain::Devnet.block_ms(),
        nonos_nox_config::SEPOLIA_BLOCK_MS,
        "a local node mines at 12 s here too"
    );
    let at = |c| address(LOCAL, c).unwrap();
    assert_eq!(at(Contract::NoxToken), address(1, Contract::NoxToken).unwrap(), "the forked NOX");
    // The Vyper set as nox/vyper/tools/devnet.py deploys it: the first local
    // account from nonce 0, in the order of nox/vyper/tools/deploy_plan.py.
    let hex = |s: &str| -> [u8; 20] {
        core::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
    };
    let set = [
        (Contract::PublisherBond, "cf7ed3acca5a467e9e704c703e8d87f634fb0fc9", 26_578_599),
        (Contract::Settlement, "dc64a140aa3e981100a9beca4e685f962f0cf6c9", 26_578_600),
        (Contract::Jury, "5fc8d32690cc91d4c39d9d3abcbd16989f875707", 26_578_601),
        (Contract::ReleaseRegistry, "0165878a594ca255338adfa4d48449f69242eb8f", 26_578_602),
        (Contract::ProofBounty, "a513e6e4b8f2a923d98304ec87f64353c4d5c853", 26_578_603),
        (Contract::Escrow, "8a791620dd6260079bf849dc5567adc3f2fdc318", 26_578_605),
        (Contract::ListingRegistry, "610178da211fef7d417bc0e6fed39f05609ad788", 26_578_606),
        (Contract::ProofAnchor, "b7f8bc63bbcad18155201308c8f3540b07f84f5e", 26_578_607),
        (Contract::TpmChallenge, "a51c1fc2f0d1a1b8494ed1fe312d7c3a78ed91c0", 26_578_608),
    ];
    for (c, a, block) in set {
        assert_eq!(at(c), hex(a), "{c:?}");
        assert_eq!(deployed(LOCAL, c).unwrap().block, block, "{c:?}");
    }
    for c in [Contract::ShieldPool, Contract::AmountPolicy] {
        assert_eq!(
            address(LOCAL, c),
            Err(ConfigError::NotDeployed(c)),
            "{c:?} has no Vyper deployment"
        );
    }
}

/// The devnet NoxChunkEscrow FORWARDER_INITCODE_HASH(), recomputed here from
/// the deployer and nonce alone: keccak256 of the Vyper
/// create_minimal_proxy_to initcode around NoxDepositForwarder, the ninth
/// contract (nonce 8) of the first local account. The escrow is the tenth.
#[cfg(feature = "devnet")]
#[test]
fn the_devnet_forwarder_initcode_hash_is_the_clone_of_the_devnet_forwarder() {
    use nonos_nox_config::{forwarder_initcode_hash, Contract};
    use sha3::{Digest, Keccak256};
    let keccak = |b: &[u8]| -> [u8; 32] { Keccak256::digest(b).into() };
    let deployer = [
        0xf3, 0x9f, 0xd6, 0xe5, 0x1a, 0xad, 0x88, 0xf6, 0xf4, 0xce, 0x6a, 0xb8, 0x82, 0x72, 0x79,
        0xcf, 0xff, 0xb9, 0x22, 0x66,
    ];
    // rlp([deployer, nonce]) for a nonce below 0x80: 0xd6 0x94 deployer nonce.
    let created = |nonce: u8| -> [u8; 20] {
        let h = keccak(&[&[0xd6, 0x94][..], &deployer, &[nonce]].concat());
        h[12..].try_into().unwrap()
    };
    assert_eq!(address(LOCAL, Contract::Escrow).unwrap(), created(9));
    let loader = [
        0x60, 0x2d, 0x3d, 0x81, 0x60, 0x09, 0x3d, 0x39, 0xf3, 0x36, 0x3d, 0x3d, 0x37, 0x3d, 0x3d,
        0x3d, 0x36, 0x3d, 0x73,
    ];
    let tail =
        [0x5a, 0xf4, 0x3d, 0x82, 0x80, 0x3e, 0x90, 0x3d, 0x91, 0x60, 0x2b, 0x57, 0xfd, 0x5b, 0xf3];
    let code = [&loader[..], &created(8), &tail].concat();
    assert_eq!(forwarder_initcode_hash(LOCAL), Some(keccak(&code)));
    assert_eq!(forwarder_initcode_hash(nonos_nox_config::MAINNET), None, "devnet only");
}
