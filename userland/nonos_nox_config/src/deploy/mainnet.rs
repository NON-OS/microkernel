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

use super::pin::{at, Pin, PinnedCode};
use super::Deployment;
use crate::final_token::NOX_FINAL;
use crate::hex::{hex20, hex32};

/// The shielded pool at tree depth 26, deployed from NON-OS/shielded-pool
/// commit 714ac3c, its contracts the same at cbbec04, the core the wallet
/// proves with (the T2 proof set, DEEP drawing a coefficient for each
/// column at z and another at gz; the gas of an operation bound by its
/// payee; relay and tip paid only to the caller): its address, the block
/// of its first deployment transaction, where a read starts, and keccak-256
/// of its whole runtime, 17,808 bytes, read at finalized block 26,627,896
/// once the deployment was checked against its source. A redeploy changes
/// this constant and nothing else: the wallet opens the pool it names and
/// the shield reads only it.
pub const MAINNET_SHIELD_POOL: Pin = Pin {
    address: hex20("afd32f7b0e40844257853473602f8cb6570e21e2"),
    block: 26_627_829,
    code: PinnedCode::Runtime(hex32(
        "c02f623fcf36bf36df1e2dc010e27ac8605bbe9242e35564816f2f90d49a4480",
    )),
};

// NOX is the ERC-20 behind this ERC-1967 proxy, which since block
// 26,574,147 runs the final implementation NONOS_NOX_FINAL: no upgrade path,
// no blacklist, no pause, no mint, and permit. A transfer of zero succeeds.
// Its Safe can only lower the 0% buy and 3% sell tax on the listed pair, so
// count what arrives, never what was sent. The pin holds the proxy to that
// implementation and its code (final_token.rs). Its block is the block of V3_1, the
// first the OS reads. The Shield pool is the depth 26 pool above, its
// runtime pinned whole; Shield L1, its policy and the marketplace are not
// on mainnet (O3).
pub const MAINNET: Deployment = Deployment {
    nox_token: at(hex20("0a26c80be4e060e688d7c23addb92cbb5d2c9eca"), 25_960_151, NOX_FINAL),
    settlement: None,
    escrow: None,
    publisher_bond: None,
    listing_registry: None,
    proof_anchor: None,
    shield_pool: Some(MAINNET_SHIELD_POOL),
    amount_policy: None,
    jury: None,
    release_registry: None,
    proof_bounty: None,
    tpm_challenge: None,
};

const _: () = assert!(MAINNET.all_read(), "every mainnet slot pins its code");
