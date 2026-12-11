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

//! Known answers for the frozen constants, from an independent implementation
//! written from the specification with BLAKE3 taken from the b3sum binary. Do
//! not re-baseline: a change here moves every commitment, tag and leaf.

use stark_proofs::crypto::stark::field::Fp;

use crate::domain::{DEVICE_DOMAIN, TAG_DOMAIN};
use crate::native::{commit, leaf, scope, tag};

fn words(v: [u64; 4]) -> [Fp; 4] {
    v.map(Fp::from_u64)
}

#[test]
fn the_domains_are_their_ascii_names() {
    assert_eq!(DEVICE_DOMAIN.to_be_bytes(), *b"NONOSDV1");
    assert_eq!(TAG_DOMAIN.to_be_bytes(), *b"NONOSTG1");
}

#[test]
fn a_device_commitment_holds() {
    let s = words([0x1111, 0x2222, 0x3333, 0x4444]);
    let want =
        [12498542759306190300, 8155002663235667937, 11205017779145142187, 6783626904244838236];
    assert_eq!(commit(&s), words(want));
}

#[test]
fn a_scope_and_its_tag_hold() {
    let e = scope(b"faucet.nonos.software", 20_000).expect("scope");
    assert_eq!(e, [Fp::from_u64(2476678180905343861), Fp::from_u64(3835201175105680633)]);
    let s = words([0x1111, 0x2222, 0x3333, 0x4444]);
    let want =
        [9719737796216736658, 17411401048696214809, 2084586678860056346, 4791691562596953882];
    assert_eq!(tag(&s, &e), words(want));
}

/// One full leaf of each kind over the digest 0x00..0x1f at slot 5: kernel,
/// capsule, pad and bootloader, the four the trees hold, word 6 slot + 1.
#[test]
fn a_leaf_of_each_kind_holds() {
    let d: [u8; 32] = core::array::from_fn(|i| i as u8);
    let want: [[u64; 4]; 4] = [
        [17558024799465070163, 16004669999634567346, 3590412962033527496, 17908776552691822013],
        [5618310165310621331, 11495094112902658952, 4436516955224775546, 15854484663247426124],
        [14344424553987987057, 778747654163330393, 12247371848272708745, 6958934780696132982],
        [17681793163949180632, 6756106090429364298, 13125215820424287932, 4151076823368393186],
    ];
    for (kind, w) in want.iter().enumerate() {
        assert_eq!(leaf(kind as u64, &d, 5), words(*w), "kind {kind}");
    }
}
