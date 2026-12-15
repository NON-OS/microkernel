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

//! The property: two stores that reconcile end with the same set, whatever
//! each held, listings and tombstones from several publishers at different
//! seqs; and a second reconciliation finds nothing to send.

mod common;

use common::{reconcile, DAY, NOW};
use world_record::store::Store;
use world_record::testing::Signer;

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn fill(st: &mut Store, signers: &[Signer], rng: &mut Rng, ops: usize) {
    for _ in 0..ops {
        let s = &signers[rng.next(signers.len() as u64) as usize];
        let app = format!("app{}", rng.next(20));
        let seq = 1 + rng.next(5);
        let bytes = if rng.next(4) == 0 {
            s.tombstone(&app, seq, NOW + DAY)
        } else {
            s.listing(&app, seq, NOW + DAY)
        };
        let _ = st.apply(bytes, NOW);
    }
}

#[test]
fn two_stores_that_reconcile_end_with_the_same_set() {
    let signers = [Signer::new(1), Signer::new(2), Signer::new(3)];
    for seed in 1..=4u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let (mut a, mut b) = (Store::new(), Store::new());
        fill(&mut a, &signers, &mut rng, 30);
        fill(&mut b, &signers, &mut rng, 30);
        let (_, sent) = reconcile(&mut a, &mut b);
        assert_eq!(a.ranks(), b.ranks(), "seed {seed}");
        assert!(sent > 0, "seed {seed}: the stores differed");
        assert_eq!(reconcile(&mut a, &mut b).1, 0, "seed {seed}: nothing left to send");
    }
}

#[test]
fn a_bucket_past_leaf_size_is_split_again_and_only_the_missing_are_sent() {
    let signers: Vec<Signer> = (10..20).map(Signer::new).collect();
    let (mut a, mut b) = (Store::new(), Store::new());
    let mut missing = 0;
    for (k, s) in signers.iter().enumerate() {
        for i in 0..64 {
            let bytes = s.listing(&format!("app{i}"), 1, NOW + DAY);
            a.apply(bytes.clone(), NOW).unwrap();
            if (k * 64 + i) % 50 != 0 {
                b.apply(bytes, NOW).unwrap();
            } else {
                missing += 1;
            }
        }
    }
    const { assert!(world_record::recon::LEAF < 640 / 16, "the first buckets hold more than a leaf") };
    let (rounds, sent) = reconcile(&mut a, &mut b);
    assert_eq!(a.ranks(), b.ranks());
    assert_eq!(sent, missing, "only the {missing} records b lacked");
    assert!(rounds > 1, "a differing bucket was split again: {rounds} rounds");
}
