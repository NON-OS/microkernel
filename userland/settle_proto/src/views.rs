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

//! The view table. Each selector is pinned by a test against its signature,
//! and each view of a contract in nox/vyper/src by
//! nox/vyper/tests/test_os_abi.py against the compiled contract. Views 30, 32
//! and 33 are the bond of the Listing market, which shares the Bond slot with
//! NoxMachineBond and has no source there; views 60 and 61 are the deployed
//! those of Sepolia pool, not those of NoxShieldPool.
//! View 87 is the id an endorsement key hash registers under now, which a
//! not-genuine TPM verdict changes; 88 is the open challenge of a machine
//! on NoxTpmChallenge. View 90 is whether bonded machines rebuilt a digest
//! from an anchor of NoxReleaseRegistry, or a jury upheld it; 91 the claim
//! of an anchor and digest, which says when a jury refuted it.

use nonos_nox_config::Contract;

use crate::view::{Arg, View};

use Arg::{Address as A, Bool, Word as W, U64, U8};
use Contract::{AmountPolicy as Y, Settlement as S, ShieldPool as X};
use Contract::{Escrow as E, ListingRegistry as R, NoxToken as N, ProofAnchor as P};
use Contract::{PublisherBond as B, ReleaseRegistry as G, TpmChallenge as C};

const fn v(id: u16, contract: Contract, sig: &'static str, sel: u32, args: &'static [Arg]) -> View {
    View { id, contract, signature: sig, selector: sel.to_be_bytes(), args }
}

pub const VIEWS: [View; 48] = [
    v(1, N, "balanceOf(address)", 0x70a08231, &[A]),
    v(2, N, "allowance(address,address)", 0xdd62ed3e, &[A, A]),
    v(3, N, "feeExempt(address)", 0x398daa85, &[A]),
    v(5, N, "noxVersion()", 0x9d7b52c2, &[]),
    v(10, S, "deposited(bytes32)", 0x1f36edcd, &[W]),
    v(11, S, "settled(bytes32)", 0xd945af1d, &[W]),
    v(12, S, "expiryOf(bytes32)", 0x40711fb0, &[W]),
    v(13, S, "closed(bytes32)", 0x3fb8c56d, &[W]),
    v(14, S, "openNonce(address)", 0xa857df04, &[A]),
    v(15, S, "credit(address)", 0xd5d44d80, &[A]),
    v(16, S, "GRACE()", 0x137d29d9, &[]),
    v(18, S, "eip712Domain()", 0x84b0196e, &[]),
    v(20, E, "orderOf(bytes32)", 0xd5a014e5, &[W]),
    v(21, E, "depositAddress(bytes32)", 0x31eecaf4, &[W]),
    v(22, E, "credit(address)", 0xd5d44d80, &[A]),
    v(23, E, "MAX_DELIVERY()", 0x503865a9, &[]),
    v(24, E, "DISPUTE_WINDOW()", 0xf585dc57, &[]),
    v(25, E, "FORWARDER_INITCODE_HASH()", 0x85cf6351, &[]),
    v(26, E, "feeBps()", 0x24a9d853, &[]),
    v(27, E, "eip712Domain()", 0x84b0196e, &[]),
    v(30, B, "bondOf(bytes32)", 0x0fb585ba, &[W]),
    v(31, B, "isActive(bytes32)", 0x5c36901c, &[W]),
    v(32, B, "deliveryAgentOf(bytes32)", 0xeeaefa92, &[W]),
    v(33, B, "MIN_BOND()", 0xe0de0fee, &[]),
    v(35, B, "credit(address)", 0xd5d44d80, &[A]),
    v(37, B, "eip712Domain()", 0x84b0196e, &[]),
    v(40, R, "releaseOf(bytes32,bytes32)", 0xfb9006bf, &[W, W]),
    v(41, R, "eip712Domain()", 0x84b0196e, &[]),
    v(50, P, "anchoredAt(bytes32,uint8,bytes32)", 0xc4aea52d, &[W, U8, W]),
    v(60, X, "claimable(uint64,address)", 0x88d8b2a7, &[U64, A]),
    v(61, X, "amountPolicy()", 0x922f2ee9, &[]),
    v(70, Y, "rules(uint64)", 0x19a747fc, &[U64]),
    v(71, Y, "isStandard(uint64,uint256)", 0x8bda9814, &[U64, W]),
    v(72, Y, "paused()", 0x5c975abb, &[]),
    v(73, Y, "scheduleOf(uint64)", 0x01e7d8d8, &[U64]),
    v(74, Y, "bps()", 0x68237329, &[]),
    v(75, Y, "settlementFee(uint64,uint256,uint256,bool)", 0x73d8e932, &[U64, W, W, Bool]),
    v(80, S, "listingOf(bytes32)", 0xddf09f1c, &[W]),
    v(81, B, "machineOf(bytes32)", 0x41819157, &[W]),
    v(82, S, "orderOf(bytes32)", 0xd5a014e5, &[W]),
    v(83, S, "epoch_now()", 0x556fbf7b, &[]),
    v(84, S, "pool_share(uint8,uint256,address)", 0x382489f0, &[U8, W, A]),
    v(85, E, "epoch_now()", 0x556fbf7b, &[]),
    v(86, E, "pool_share(uint8,uint256,address)", 0x382489f0, &[U8, W, A]),
    v(87, B, "machineIdOf(bytes32)", 0x895fdc90, &[W]),
    v(88, C, "challengeOf(bytes32)", 0xee9e9c4b, &[W]),
    v(90, G, "reproduced(bytes32,bytes32)", 0x001588bf, &[W, W]),
    v(91, G, "claimOf(bytes32)", 0x903fafea, &[W]),
];
