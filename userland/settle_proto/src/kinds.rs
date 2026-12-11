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

//! The kinds of INTENT, numbered from 1. Each names the contract that is its
//! `to` and the calls whose selector belongs to it. Each selector is pinned
//! by a test against its signature, and each call on a contract of
//! nox/vyper/src by nox/vyper/tests/test_os_abi.py against the compiled
//! contract. 17, 18 and 19 withdraw a credit: withdraw_credit(address) on
//! the settlement, withdrawCredit(address) on the Escrow and the Bond
//! (v1.4.6). 20 is the Shield pool claim(assetId, to) (v1.4.17), on the
//! deployed Sepolia pool, not NoxShieldPool. 21 to 29 are the work
//! contracts' calls
//! (abi/NOX_WORK_V1.md): listings, purchases and disputes, bounties and
//! pools on the settlement; registration (raw, or from the kernel bound
//! quote), exit, warm-up and proofs of lying on the machine bond; draws,
//! votes, appeals and credit on the jury (v1.2). 30 is the release
//! registry anchors, attestations, challenges and credit; 31 the proof
//! bounty posts, claims, seals and credit (abi/NOX_WORK_V1_2.md). Kinds 2
//! to 5 are the bond of the Listing market, which shares the Bond slot with
//! NoxMachineBond and has no source in nox/vyper/src.

use nonos_nox_config::Contract;

use Contract::{Escrow as E, ListingRegistry as R, NoxToken as N, ProofAnchor as P};
use Contract::{Jury as J, PublisherBond as B, Settlement as S, ShieldPool as X};
use Contract::{ProofBounty as Q, ReleaseRegistry as G};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Kind {
    pub id: u8,
    pub contract: Contract,
    pub calls: &'static [(&'static str, u32)],
}

const fn k(id: u8, contract: Contract, calls: &'static [(&'static str, u32)]) -> Kind {
    Kind { id, contract, calls }
}

/// A signature "T" is OrderTerms' tuple, and its "V" is
/// The tuple of Voucher, so each table line stays one line.
pub const ORDER_TERMS_TUPLE: &str = "(bytes32,bytes32,bytes32,address,address,uint256,uint64,\
uint64,bytes32,uint64,bytes32,bytes32,bytes32,bytes32)";
pub const VOUCHER_TUPLE: &str =
    "(bytes32,address,address,bytes32,bytes32,uint256,uint64,uint64,bytes32)";
/// The work contracts' tuples: "L" a Listing, "M" the Statement of a machine,
/// "G" a bond Registration, and "P" below.
pub const LISTING_TUPLE: &str =
    "(uint8,uint8,bytes32,uint256,address,bytes32,bytes32,uint256,bytes32)";
pub const STATEMENT_TUPLE: &str = "(bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32)";
pub const REGISTRATION_TUPLE: &str =
    "(bytes32,bytes32,bytes32,address,address,bytes32,bytes32,uint64)";
/// "P" the kernel quote binding: registry root, release set and DMA
/// posture (nonos.attest.bind.v4).
pub const POSTURE_TUPLE: &str = "(bytes32,bytes32,uint8,bool,uint32,uint32)";

pub const KINDS: [Kind; 31] = [
    k(1, N, &[("approve(address,uint256)", 0x095ea7b3)]),
    k(2, B, &[("bond(bytes32,uint256)", 0x51f93215)]),
    k(3, B, &[("setDeliveryAgent(bytes32,address)", 0xc6a70f23)]),
    k(4, B, &[("requestUnbond(bytes32)", 0x977d178f)]),
    k(5, B, &[("withdraw(bytes32)", 0x8e19899e)]),
    k(6, R, &[("publish(bytes32,bytes32,bytes32,bytes32,bytes32,string)", 0x8a6b25dd)]),
    k(7, R, &[("withdraw(bytes32,bytes32)", 0x63615149)]),
    k(8, P, &[("anchor(bytes32,uint8,bytes32)", 0x5c4993f7)]),
    k(9, E, &[("fund(T)", 0xb18d590d), ("fundFrom(T,uint256)", 0xaba72c43)]),
    k(10, E, &[("dispute(T,uint64,bytes,bytes32,bytes32[],bytes32[])", 0xd84d6ef9)]),
    k(11, E, &[("refund(T,address,bytes32)", 0xa3814a14)]),
    k(12, E, &[("release(T)", 0x2fc866f5)]),
    k(13, S, &[("open(address,bytes32,uint256,uint64,address)", 0x631969a5)]),
    k(14, S, &[("topUp(bytes32,uint256)", 0xb67644b9)]),
    k(15, S, &[("close(bytes32)", 0x39c79e0c)]),
    k(16, S, &[("settle(V[],bytes[])", 0x13508ec8)]),
    k(17, S, &[("withdraw_credit(address)", 0x1233f45e)]),
    k(18, E, &[("withdrawCredit(address)", 0x6c8cc9d9)]),
    k(19, B, &[("withdrawCredit(address)", 0x6c8cc9d9)]),
    k(20, X, &[("claim(uint64,address)", 0x881a1ce0)]),
    k(21, S, &[("list(L,M,bytes)", 0xac196dd1), ("delist(bytes32)", 0x2d0a85aa)]),
    k(22, S, &[("buy(bytes32,uint256)", 0x0ddeb632), ("buyEscrowed(bytes32,uint256)", 0xbbaedae7)]),
    k(23, S, &[("confirm(bytes32)", 0x797af627), ("collect(bytes32)", 0x497777d5)]),
    k(24, S, &[("contest(bytes32)", 0x1548fc02), ("challengeScore(bytes32)", 0x2f736b1d)]),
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
            ("register(G,P,bytes,bytes32,bytes32,bytes32[],uint256)", 0x66ab165a),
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
];
