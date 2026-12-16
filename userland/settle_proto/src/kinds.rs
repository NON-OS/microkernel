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
//! NoxMachineBond and has no source in nox/vyper/src. Kind 32 is the TPM
//! challenge: a paid challenge of a machine, the daily audit and credit
//! (nox/vyper/docs/specification-tpm-challenge.md).

use nonos_nox_config::Contract;

use Contract::{Escrow as E, ListingRegistry as R, NoxToken as N, ProofAnchor as P};
use Contract::{PublisherBond as B, Settlement as S, ShieldPool as X};

use crate::kinds_work::WORK;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Kind {
    pub id: u8,
    pub contract: Contract,
    pub calls: &'static [(&'static str, u32)],
}

pub(crate) const fn k(id: u8, contract: Contract, calls: &'static [(&'static str, u32)]) -> Kind {
    Kind { id, contract, calls }
}

/// Every kind, 1 to 32: the one-line kinds here, and 25 to 32, the work
/// contract calls, in kinds_work.rs.
pub const KINDS: [Kind; 32] = join(&FIRST, &WORK);

const fn join(a: &[Kind; 24], b: &[Kind; 8]) -> [Kind; 32] {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23] =
        *a;
    let [b0, b1, b2, b3, b4, b5, b6, b7] = *b;
    [
        a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19,
        a20, a21, a22, a23, b0, b1, b2, b3, b4, b5, b6, b7,
    ]
}

const FIRST: [Kind; 24] = [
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
];
