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

//! A batch of microdescriptors taken into the table at once holds what
//! taking them one by one held: the same digests in order, each the one
//! met first, nothing held twice, and the same count added.

use alloc::vec::Vec;

use crate::directory::microdesc::Microdesc;
use crate::manager::relays::take;

fn md(tag: u8) -> Microdesc {
    Microdesc { ntor_onion_key: [tag; 32], ..Microdesc::default() }
}

/* As dir_micro.rs took each one before. */
fn one_by_one(held: &mut Vec<([u8; 32], Microdesc)>, got: &[([u8; 32], Microdesc)]) -> usize {
    let mut added = 0;
    for (d, m) in got {
        if let Err(at) = held.binary_search_by(|(h, _)| h.cmp(d)) {
            held.insert(at, (*d, m.clone()));
            added += 1;
        }
    }
    added
}

fn digest(n: u32) -> [u8; 32] {
    let mut d = [0u8; 32];
    d[..4].copy_from_slice(&n.wrapping_mul(2_654_435_761).to_be_bytes());
    d[4..8].copy_from_slice(&n.to_be_bytes());
    d
}

fn view(t: &[([u8; 32], Microdesc)]) -> Vec<([u8; 32], [u8; 32])> {
    t.iter().map(|(d, m)| (*d, m.ntor_onion_key)).collect()
}

#[test]
fn a_batch_taken_at_once_holds_what_one_by_one_held() {
    let (mut old, mut new) = (Vec::new(), Vec::new());
    let mut seed = 7u32;
    for batch in 0..40u32 {
        let mut got = Vec::new();
        for i in 0..92u32 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            /* Some named again, in this batch or an earlier one. */
            let n = if i % 9 == 0 { seed % (batch * 92 + i + 1) } else { batch * 92 + i };
            got.push((digest(n), md((seed >> 8) as u8)));
        }
        let want = one_by_one(&mut old, &got);
        assert_eq!(take(&mut new, got), want, "batch {batch}: the count added");
        assert_eq!(view(&new), view(&old), "batch {batch}");
    }
    assert!(new.windows(2).all(|w| w[0].0 < w[1].0), "ordered, none twice");
    assert!(new.len() > 3000);
}

#[test]
fn an_empty_batch_or_table_and_one_all_held_change_nothing_else() {
    let mut held = Vec::new();
    assert_eq!(take(&mut held, Vec::new()), 0);
    let got: Vec<_> = (0..5).map(|n| (digest(n), md(n as u8))).collect();
    assert_eq!(take(&mut held, got.clone()), 5);
    let again: Vec<_> = got.iter().map(|(d, _)| (*d, md(99))).collect();
    assert_eq!(take(&mut held, again), 0);
    assert!(held.iter().all(|(_, m)| m.ntor_onion_key != [99; 32]), "the one held stays");
    let first = (digest(50), md(1));
    let twice = vec![first.clone(), (digest(50), md(2))];
    assert_eq!(take(&mut held, twice), 1);
    let at = held.binary_search_by(|(h, _)| h.cmp(&first.0)).unwrap();
    assert_eq!(held[at].1.ntor_onion_key, [1; 32], "the first met");
}

#[test]
fn net_anon_takes_each_batch_at_once() {
    let fetch = include_str!("../../../capsule_net_anon/src/manager/dir_micro.rs");
    assert!(fetch.contains("let added = take(&mut state.micro, got);"));
    assert!(!fetch.contains("state.micro.insert("));
}
