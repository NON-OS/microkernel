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

use super::pin::at;
use super::Deployment;
use crate::final_token::NOX_FINAL;
use crate::hex::hex20;

// NOX is the ERC-20 behind this ERC-1967 proxy, which since block
// 26,574,147 runs the final implementation NONOS_NOX_FINAL: no upgrade path,
// no blacklist, no pause, no mint, and permit. A transfer of zero succeeds.
// Its Safe can only lower the 0% buy and 3% sell tax on the listed pair, so
// count what arrives, never what was sent. The pin holds the proxy to that
// implementation and its code (final_token.rs). Its block is the block of V3_1, the
// first the OS reads. No other contract is deployed for the OS on mainnet,
// and Shield L1 is not on mainnet (O3).
pub const MAINNET: Deployment = Deployment {
    nox_token: at(hex20("0a26c80be4e060e688d7c23addb92cbb5d2c9eca"), 25_960_151, NOX_FINAL),
    settlement: None,
    escrow: None,
    publisher_bond: None,
    listing_registry: None,
    proof_anchor: None,
    shield_pool: None,
    amount_policy: None,
    jury: None,
    release_registry: None,
    proof_bounty: None,
    tpm_challenge: None,
};

const _: () = assert!(MAINNET.all_read(), "every mainnet slot pins its code");
