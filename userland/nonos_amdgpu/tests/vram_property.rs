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

//! Long random runs over a larger range, with requests the exhaustive walk
//! does not make: sizes off page grain, alignments that are not powers of
//! two or are larger than the range, ids never issued.

mod vram_model;

use nonos_amdgpu::vram::PAGE;
use vram_model::step::{Op, World};

/// xorshift64*, seeded per run so a failure names its seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn op(r: &mut Rng, issued: u64) -> Op {
    let owner = r.below(3) as u32;
    if r.below(5) < 3 {
        let size = match r.below(10) {
            0 => r.below(3 * PAGE),
            _ => (1 + r.below(12)) * PAGE,
        };
        let align = match r.below(10) {
            0 => r.below(1 << 20),
            1 => 1 << (20 + r.below(44)),
            _ => PAGE << r.below(4),
        };
        Op::Alloc { owner, size, align }
    } else {
        Op::Free { owner, id: r.below(issued + 3), fail: r.below(8) == 0 }
    }
}

#[test]
fn random_runs_keep_the_rules() {
    for seed in 1..=64u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut world = World::<16>::new(0x10_0000, 64);
        for _ in 0..2_000 {
            let o = op(&mut r, world.reference.next_id);
            world.apply(o);
        }
    }
}
