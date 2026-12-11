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

//! The local test chain (P5, development images only): an anvil fork of
//! mainnet at block 26,578,595, run as chain 31337, as
//! nox/vyper/tools/devnet.py brings it up. NOX is the forked mainnet token,
//! on its final implementation. The other contracts are the Vyper set,
//! sent by the first local account from nonce 0 exactly as
//! nox/vyper/tools/deploy_plan.py plans it, one block each from 26,578,596:
//! NoxV4Openings, NoxV4Verifier and NoxQuoteCheck (no slot here), then
//! NoxMachineBond in the PublisherBond slot (abi/NOX_WORK_V1.md section 1),
//! NoxWorkSettlement, NoxJury, NoxReleaseRegistry and NoxProofBounty
//! (abi/NOX_WORK_V1_2.md), NoxDepositForwarder (no slot), NoxChunkEscrow,
//! NoxListingRegistry and NoxProofAnchor. Each block is where that
//! contract was created. The Vyper NoxShieldPool is not in the plan, and
//! no Vyper contract serves the amount policy, so those two slots stay
//! empty.

use super::deployment::at;
use super::Deployment;
use crate::hex::hex20;

const NOX: [u8; 20] = hex20("0a26c80be4e060e688d7c23addb92cbb5d2c9eca");
const BOND: [u8; 20] = hex20("cf7ed3acca5a467e9e704c703e8d87f634fb0fc9");
const SETTLEMENT: [u8; 20] = hex20("dc64a140aa3e981100a9beca4e685f962f0cf6c9");
const JURY: [u8; 20] = hex20("5fc8d32690cc91d4c39d9d3abcbd16989f875707");
const REGISTRY: [u8; 20] = hex20("0165878a594ca255338adfa4d48449f69242eb8f");
const PROOFS: [u8; 20] = hex20("a513e6e4b8f2a923d98304ec87f64353c4d5c853");
const ESCROW: [u8; 20] = hex20("8a791620dd6260079bf849dc5567adc3f2fdc318");
const LISTINGS: [u8; 20] = hex20("610178da211fef7d417bc0e6fed39f05609ad788");
const ANCHOR: [u8; 20] = hex20("b7f8bc63bbcad18155201308c8f3540b07f84f5e");

pub const DEVNET: Deployment = Deployment {
    nox_token: at(NOX, 25_960_151),
    settlement: at(SETTLEMENT, 26_578_600),
    escrow: at(ESCROW, 26_578_605),
    publisher_bond: at(BOND, 26_578_599),
    listing_registry: at(LISTINGS, 26_578_606),
    proof_anchor: at(ANCHOR, 26_578_607),
    shield_pool: None,
    amount_policy: None,
    jury: at(JURY, 26_578_601),
    release_registry: at(REGISTRY, 26_578_602),
    proof_bounty: at(PROOFS, 26_578_603),
};
