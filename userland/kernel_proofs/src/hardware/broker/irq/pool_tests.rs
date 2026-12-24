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

// The broker vector pool as src/hardware/broker/irq/slots/bitmap.rs keeps
// it: a run never reaches past the 64 vectors, two runs never share one, a
// run that does not fit takes nothing, and a free out of range frees nothing.

extern crate std;

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};
use std::vec::Vec;

use super::slots::{free_contiguous, free_slot, try_alloc_contiguous, try_alloc_slot};
use crate::arch::interrupt::broker::{
    slot_of, vector_of, BROKER_VEC_COUNT, BROKER_VEC_MAX, BROKER_VEC_MIN,
};

// The pool is one static: each test holds it alone, from an empty pool.
static POOL: Mutex<()> = Mutex::new(());

fn empty_pool() -> MutexGuard<'static, ()> {
    let held = POOL.lock().unwrap_or_else(|e| e.into_inner());
    free_contiguous(0, BROKER_VEC_COUNT);
    held
}

fn take_all_singles() -> Vec<usize> {
    let mut got = Vec::new();
    while let Some(s) = try_alloc_slot() {
        got.push(s);
        assert!(got.len() <= BROKER_VEC_COUNT, "the pool handed out more than it holds");
    }
    got
}

#[test]
fn a_run_is_refused_when_empty_or_wider_than_the_pool() {
    let _pool = empty_pool();
    assert_eq!(try_alloc_contiguous(0), None);
    assert_eq!(try_alloc_contiguous(BROKER_VEC_COUNT + 1), None);
    assert_eq!(try_alloc_contiguous(usize::MAX), None);
    assert_eq!(take_all_singles().len(), BROKER_VEC_COUNT, "a refused run took a vector");
}

#[test]
fn the_whole_pool_is_one_run_and_then_nothing_is_left() {
    let _pool = empty_pool();
    assert_eq!(try_alloc_contiguous(BROKER_VEC_COUNT), Some(0));
    assert_eq!(try_alloc_slot(), None);
    assert_eq!(try_alloc_contiguous(1), None);
}

#[test]
fn single_vectors_are_each_handed_out_once() {
    let _pool = empty_pool();
    let got = take_all_singles();
    let set: BTreeSet<usize> = got.iter().copied().collect();
    assert_eq!(got.len(), BROKER_VEC_COUNT);
    assert_eq!(set.len(), BROKER_VEC_COUNT);
    assert!(set.iter().all(|&s| s < BROKER_VEC_COUNT));
    free_slot(37);
    assert_eq!(try_alloc_slot(), Some(37));
    assert_eq!(try_alloc_slot(), None);
}

#[test]
fn runs_never_share_a_vector_and_stop_inside_the_pool() {
    let _pool = empty_pool();
    let mut taken = BTreeSet::new();
    for n in [3usize, 5, 7, 1, 9, 11, 13, 2, 8, 4, 6] {
        if let Some(base) = try_alloc_contiguous(n) {
            assert!(base + n <= BROKER_VEC_COUNT, "run {base}+{n} passes the pool");
            for s in base..base + n {
                assert!(taken.insert(s), "slot {s} handed out twice");
            }
        }
    }
    let rest = take_all_singles();
    for s in rest {
        assert!(taken.insert(s), "slot {s} handed out twice");
    }
    assert_eq!(taken.len(), BROKER_VEC_COUNT);
}

#[test]
fn a_run_that_does_not_fit_takes_nothing() {
    let _pool = empty_pool();
    assert_eq!(try_alloc_contiguous(BROKER_VEC_COUNT), Some(0));
    free_contiguous(20, 2);
    assert_eq!(try_alloc_contiguous(3), None);
    assert_eq!(try_alloc_contiguous(2), Some(20));
    assert_eq!(try_alloc_slot(), None);
}

#[test]
fn a_free_past_the_pool_frees_nothing() {
    let _pool = empty_pool();
    assert_eq!(try_alloc_contiguous(BROKER_VEC_COUNT), Some(0));
    free_contiguous(BROKER_VEC_COUNT - 4, 8);
    free_contiguous(0, BROKER_VEC_COUNT + 1);
    free_contiguous(usize::MAX - 1, 4);
    free_contiguous(5, 0);
    assert_eq!(try_alloc_slot(), None);
}

#[test]
fn a_slot_past_the_pool_frees_nothing() {
    let _pool = empty_pool();
    assert_eq!(try_alloc_contiguous(BROKER_VEC_COUNT), Some(0));
    for idx in [BROKER_VEC_COUNT, BROKER_VEC_COUNT + 1, 127, usize::MAX] {
        free_slot(idx);
    }
    assert_eq!(try_alloc_slot(), None);
}

#[test]
fn eight_cores_taking_at_once_get_each_vector_once() {
    let _pool = empty_pool();
    let hands: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                let mut got = Vec::new();
                loop {
                    let next = if i % 2 == 0 {
                        try_alloc_slot().map(|s| (s, 1))
                    } else {
                        try_alloc_contiguous(3)
                            .map(|b| (b, 3))
                            .or_else(|| try_alloc_slot().map(|s| (s, 1)))
                    };
                    match next {
                        Some(r) => got.push(r),
                        None => return got,
                    }
                    assert!(got.len() <= BROKER_VEC_COUNT, "one core took more than the pool");
                }
            })
        })
        .collect();
    let mut taken = BTreeSet::new();
    for h in hands {
        for (base, n) in h.join().unwrap() {
            assert!(base + n <= BROKER_VEC_COUNT);
            for s in base..base + n {
                assert!(taken.insert(s), "slot {s} handed to two cores");
            }
        }
    }
    assert_eq!(taken.len(), BROKER_VEC_COUNT);
}

// Seeded runs of takes and frees against a plain model of the pool.
#[test]
fn takes_and_frees_match_a_model_of_the_pool() {
    let _pool = empty_pool();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut model = [false; 64];
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for _ in 0..20_000 {
        let r = next();
        if r % 3 == 0 && !runs.is_empty() {
            let (base, n) = runs.swap_remove((r as usize / 3) % runs.len());
            free_contiguous(base, n);
            model[base..base + n].iter_mut().for_each(|m| *m = false);
            continue;
        }
        let n = (r >> 8) as usize % 70;
        let fits = (n != 0 && n <= BROKER_VEC_COUNT)
            .then(|| (0..=BROKER_VEC_COUNT - n).find(|&b| model[b..b + n].iter().all(|m| !*m)))
            .flatten();
        let got = try_alloc_contiguous(n);
        assert_eq!(got, fits, "a run of {n} from {model:?}");
        if let Some(base) = got {
            model[base..base + n].iter_mut().for_each(|m| *m = true);
            runs.push((base, n));
        }
    }
}

#[test]
fn every_slot_is_a_broker_vector_and_a_run_stays_below_the_top() {
    for slot in 0..BROKER_VEC_COUNT {
        let v = vector_of(slot).expect("a pool slot has a vector");
        assert!((BROKER_VEC_MIN..=BROKER_VEC_MAX).contains(&v));
        assert_eq!(slot_of(v), Some(slot));
    }
    assert_eq!(vector_of(BROKER_VEC_COUNT), None);
    assert_eq!(slot_of(BROKER_VEC_MIN - 1), None);
    assert_eq!(slot_of(BROKER_VEC_MAX + 1), None);
    // A run's vectors are base + i in a u8: the last never passes the pool.
    for base in 0..BROKER_VEC_COUNT {
        for n in 1..=BROKER_VEC_COUNT - base {
            let first = vector_of(base).unwrap();
            assert!(first.checked_add((n - 1) as u8).is_some_and(|v| v <= BROKER_VEC_MAX));
        }
    }
}
