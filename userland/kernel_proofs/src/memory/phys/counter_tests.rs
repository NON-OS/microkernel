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

//! The free count of the allocator (AllocatorState::free, kept by bitmap/view.rs)
//! equals a count of the clear bits after every step of any interleaving of
//! takes, frees, claims, reported frees and quarantine holds: every one of
//! a small model of three steps from every map of four frames, and long
//! random runs over larger maps.

use super::alloc_support::{Host, Map, Rng, PAGE};
use super::allocator::{claim_keeping, free_reported, free_run};
use super::bitmap::{clear_bit_range, set_bit_range};
use super::quarantine;

/// One step of the model: an ordinary take or free of one frame or a run,
/// a keeping claim, a free, a reported free, a quarantine hold, an init.
#[derive(Clone, Copy, Debug)]
enum Op {
    Take(usize),
    Give(usize),
    TakeRun(usize, usize),
    GiveRun(usize, usize),
    Claim(usize, usize),
    Free(usize, usize),
    Reported(usize, usize),
    Hold(usize, usize),
    Zero,
}

fn apply(m: &mut Map, op: Op) {
    let addr = |i: usize| Map::addr(i);
    match op {
        Op::Take(i) => m.set(i),
        Op::Give(i) => m.clear(i),
        Op::TakeRun(i, n) => drop(m.s.bits().map(|mut b| set_bit_range(&mut b, i, n))),
        Op::GiveRun(i, n) => drop(m.s.bits().map(|mut b| clear_bit_range(&mut b, i, n))),
        Op::Claim(n, keep) => drop(claim_keeping(&mut Host::new(m), n, 1, keep)),
        Op::Free(i, n) => drop(free_run(&mut m.s, addr(i), n, false)),
        Op::Reported(i, n) => drop(free_reported(&mut Host::new(m), addr(i), n)),
        Op::Hold(i, n) => quarantine::hold(addr(i), n as u64 * PAGE),
        Op::Zero => drop(m.s.bits().map(|mut b| b.zero())),
    }
}

fn alphabet(len: usize) -> Vec<Op> {
    let mut ops = vec![Op::Zero];
    for i in 0..len {
        ops.extend([Op::Take(i), Op::Give(i)]);
        for n in 1..=len - i {
            ops.extend([Op::TakeRun(i, n), Op::GiveRun(i, n), Op::Free(i, n), Op::Reported(i, n)]);
        }
        ops.push(Op::Hold(i, 1));
    }
    for n in 1..=len {
        ops.extend([Op::Claim(n, 0), Op::Claim(n, 1)]);
    }
    ops
}

#[test]
fn the_count_is_the_clear_bits_after_every_three_steps_from_every_small_map() {
    const LEN: usize = 4;
    let ops = alphabet(LEN);
    let mut seqs = 0usize;
    for pattern in 0u32..(1 << LEN) {
        let used: Vec<bool> = (0..LEN).map(|i| pattern >> i & 1 == 1).collect();
        for &a in &ops {
            for &b in &ops {
                for &c in &ops {
                    quarantine::clear();
                    let mut m = Map::of(&used);
                    assert_eq!(m.s.free_frames(), m.recount());
                    for op in [a, b, c] {
                        apply(&mut m, op);
                        assert_eq!(m.s.free_frames(), m.recount(), "{used:?} {a:?} {b:?} {c:?}");
                    }
                    seqs += 1;
                }
            }
        }
    }
    quarantine::clear();
    assert_eq!(seqs, 16 * ops.len().pow(3));
}

#[test]
fn the_count_is_the_clear_bits_after_every_step_of_random_runs() {
    let mut r = Rng(0xA076_1D64_78BD_642F);
    for _ in 0..60 {
        quarantine::clear();
        let len = 1 + r.below(700);
        let mut m = Map::new(len);
        for _ in 0..400 {
            let (i, n) = (r.below(len + 2), 1 + r.below(len / 3 + 2));
            let op = match r.below(9) {
                0 => Op::Take(i.min(len - 1)),
                1 => Op::Give(i.min(len - 1)),
                2 => Op::TakeRun(i, n),
                3 => Op::GiveRun(i, n),
                4 => Op::Claim(n, r.below(8)),
                5 => Op::Free(i, n),
                6 => Op::Reported(i, n),
                7 if r.below(10) == 0 => Op::Hold(i, n),
                8 if r.below(20) == 0 => Op::Zero,
                _ => Op::Take(r.below(len)),
            };
            apply(&mut m, op);
            assert_eq!(m.s.free_frames(), m.recount(), "len {len} {op:?}");
        }
    }
    quarantine::clear();
}
