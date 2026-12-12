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

//! INTENT kinds 25 to 32, the calls of the work contracts (kinds.rs).

use nonos_nox_config::Contract;

use Contract::{Jury as J, PublisherBond as B, Settlement as S};
use Contract::{ProofBounty as Q, ReleaseRegistry as G, TpmChallenge as C};

use crate::kinds::{k, Kind};

pub(crate) const WORK: [Kind; 8] = [
    k(
        25,
        S,
        &[
            ("post(bytes32,uint256,uint64,uint64)", 0x6a4b8032),
            ("claimBounty(bytes32,M,bytes)", 0x4c00e7f5),
        ],
    ),
    k(
        26,
        S,
        &[
            ("openVault(bytes32,bytes32,bytes32)", 0xc9b51177),
            ("lapseBounty(bytes32)", 0x39308ce5),
            ("claim_pool(uint8,uint256,address)", 0x5ffbb9ba),
        ],
    ),
    k(
        27,
        B,
        &[
            ("register(G,P,bytes,bytes32,bytes32,uint256)", 0x138bf8b3),
            ("reattest(bytes32,bytes32,bytes32,uint64,P,bytes,bytes32,bytes32)", 0x12228a9f),
        ],
    ),
    k(
        28,
        B,
        &[
            ("topUpBond(bytes32,uint256)", 0x0b92c1a7),
            ("requestExit(bytes32)", 0x34980aaa),
            ("withdrawBond(bytes32)", 0x7285e1ac),
            ("warm(bytes32)", 0xaafcbb76),
            ("claimRewards(bytes32)", 0x7790ddc6),
            ("proveEquivocation(M,bytes,M,bytes)", 0xc953dce6),
            ("proveContradiction(M,bytes)", 0x6422d9d0),
        ],
    ),
    k(
        29,
        J,
        &[
            ("draw(bytes32)", 0x629374ab),
            ("draw(bytes32,bytes)", 0xa0f78c76),
            ("commitVote(bytes32,bytes32,bytes32)", 0xce5470d7),
            ("revealVote(bytes32,bytes32,uint256,bytes32)", 0x8748cb63),
            ("resolve(bytes32)", 0x5c23bdf5),
            ("appeal(bytes32)", 0xece1de44),
            ("finalize(bytes32)", 0x92584d80),
            ("withdrawCredit(address)", 0x6c8cc9d9),
        ],
    ),
    k(
        30,
        G,
        &[
            ("publish(bytes32,bytes32,bytes32)", 0x155c4a4e),
            ("attest(bytes32,bytes32,bytes32)", 0x83c30871),
            ("challenge(bytes32,bytes32)", 0xada3a764),
            ("releaseLock(bytes32,bytes32)", 0xbec98858),
            ("withdrawCredit(address)", 0x6c8cc9d9),
        ],
    ),
    k(
        31,
        Q,
        &[
            ("post(bytes32,uint256,uint64,uint64)", 0x6a4b8032),
            ("postSealed(bytes32,uint256,uint64,uint64)", 0x7bd73db5),
            ("commit(bytes32,bytes32,bytes32)", 0xe4e5b258),
            ("reveal(bytes32,bytes32,bytes32,bytes32)", 0x832913c6),
            ("judge(bytes32)", 0xe4103143),
            ("setSealKey(bytes32,bytes32)", 0x1b6ef167),
            ("seal(bytes32,bytes32,bytes[5])", 0x58df6d38),
            ("withdrawCredit(address)", 0x6c8cc9d9),
        ],
    ),
    k(
        32,
        C,
        &[
            ("challenge(bytes32)", 0xcffd46dc),
            ("audit()", 0x1ddc0ef0),
            ("audit(bytes)", 0xec01413d),
            ("withdrawCredit(address)", 0x6c8cc9d9),
        ],
    ),
];
