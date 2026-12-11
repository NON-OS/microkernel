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
    use nonos_nox_config::Contract;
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
    assert_ne!(at(Contract::Settlement), at(Contract::PublisherBond));
    assert_ne!(at(Contract::Jury), at(Contract::Settlement));
    // tools/devnet.sh fourth and fifth deployments, the clients of the jury.
    let hex = |s: &str| -> [u8; 20] {
        core::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
    };
    assert_eq!(at(Contract::ReleaseRegistry), hex("cf7ed3acca5a467e9e704c703e8d87f634fb0fc9"));
    assert_eq!(at(Contract::ProofBounty), hex("dc64a140aa3e981100a9beca4e685f962f0cf6c9"));
    let rest = [
        Contract::Escrow,
        Contract::ListingRegistry,
        Contract::ProofAnchor,
        Contract::ShieldPool,
        Contract::AmountPolicy,
    ];
    for c in rest {
        assert_eq!(
            address(LOCAL, c),
            Err(ConfigError::NotDeployed(c)),
            "{c:?} is not in version 1"
        );
    }
}
