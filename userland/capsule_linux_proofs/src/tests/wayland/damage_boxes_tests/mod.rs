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

//! The boxes a client said changed, kept apart (wayland/damage_boxes.rs): never
//! more than four, every pixel said in a box kept, and every box inside the one
//! box round all said (damage.rs), moved and cut to the box a commit shows too.

use std::collections::BTreeSet;

use crate::damage::Damage;
use crate::damage_boxes::{Boxes, Corners};

mod cases;
mod guest_words;
mod random_runs;

type Named = (i32, i32, i32, i32);

fn pixels((x0, y0, x1, y1): Corners) -> impl Iterator<Item = (u32, u32)> {
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x, y)))
}

fn kept(b: &Boxes) -> BTreeSet<(u32, u32)> {
    b.iter().flat_map(pixels).collect()
}

fn add_all(named: &[Named], scale: u32) -> (Boxes, Damage) {
    named
        .iter()
        .fold((Boxes::default(), Damage::None), |(b, d), &n| (b.add(n, scale), d.add(n, scale)))
}

/// A small generator, so a failing run names its seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self, n: i32) -> i32 {
        self.0 =
            self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % n as u64) as i32
    }
}

fn named(r: &mut Rng) -> Vec<Named> {
    (0..1 + r.next(9))
        .map(|_| (r.next(70) - 6, r.next(50) - 6, r.next(30) - 2, r.next(20) - 2))
        .collect()
}
