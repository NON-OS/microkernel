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
//! mainnet at block 26,550,773, run as chain 31337. NOX is the forked V3_1
//! token. The addresses are those of the Solidity reference in
//! nox/package/contracts as a devnet script, no longer in the tree, placed
//! it; that reference is never deployed on a real chain, and the deployable
//! Vyper set is planned by nox/vyper/tools/deploy_plan.py. The work
//! contracts are the first three deployments of the first local account:
//! the bond in the PublisherBond slot,
//! the settlement in the Settlement slot, the jury in its own
//! (abi/NOX_WORK_V1.md section 1), then the release registry and the proof
//! bounty, the two clients of the jury (abi/NOX_WORK_V1_2.md). Version 1 keeps listings in the
//! settlement and serves none of the calls of the ListingRegistry, so that
//! slot stays undeployed, with the chunked escrow, ProofAnchor and Shield.

use super::deployment::at;
use super::Deployment;
use crate::hex::hex20;

const NOX: [u8; 20] = hex20("0a26c80be4e060e688d7c23addb92cbb5d2c9eca");
const BOND: [u8; 20] = hex20("5fbdb2315678afecb367f032d93f642f64180aa3");
const SETTLEMENT: [u8; 20] = hex20("e7f1725e7734ce288f8367e1bb143e90bb3f0512");
const JURY: [u8; 20] = hex20("9fe46736679d2d9a65f0992f2272de9f3c7fa6e0");
const REGISTRY: [u8; 20] = hex20("cf7ed3acca5a467e9e704c703e8d87f634fb0fc9");
const PROOFS: [u8; 20] = hex20("dc64a140aa3e981100a9beca4e685f962f0cf6c9");

pub const DEVNET: Deployment = Deployment {
    nox_token: at(NOX, 25_960_151),
    settlement: at(SETTLEMENT, 26_550_775),
    escrow: None,
    publisher_bond: at(BOND, 26_550_774),
    listing_registry: None,
    proof_anchor: None,
    shield_pool: None,
    amount_policy: None,
    jury: at(JURY, 26_550_776),
    release_registry: at(REGISTRY, 26_550_777),
    proof_bounty: at(PROOFS, 26_550_778),
};
