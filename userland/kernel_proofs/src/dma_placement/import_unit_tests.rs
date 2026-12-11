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

//! A surface import on a 16 KiB unit (confine::map_import) admits its runs
//! only when every run is whole units: then each leaf the unit installs
//! holds frames of the surface alone. Checked against a model that lists
//! every frame the leaves of a run would reach, over random runs of frames.

extern crate std;

use std::collections::BTreeSet;
use std::vec::Vec;

use super::unit_rule::{whole_units, FRAME};

const DART: u64 = 1 << 14;

#[test]
fn every_run_of_frames_fits_a_frame_unit() {
    assert!(whole_units(&[(0x1000, FRAME), (0x9000, 3 * FRAME)], FRAME));
}

#[test]
fn a_dart_takes_whole_aligned_units_and_nothing_else() {
    assert!(whole_units(&[(0x4000, DART), (0x10_0000, 2 * DART)], DART));
    assert!(!whole_units(&[(0x5000, DART)], DART), "a run off a unit boundary");
    assert!(!whole_units(&[(0x4000, DART + FRAME)], DART), "a run ending inside a unit");
    let one_bad = [(0x4000, DART), (0x9000, FRAME), (0x20_0000, DART)];
    assert!(!whole_units(&one_bad, DART), "one short run refuses the whole surface");
}

/// The frames the leaves of the unit would reach if it mapped `runs`.
fn reached(runs: &[(u64, u64)], unit: u64) -> BTreeSet<u64> {
    let mut out = BTreeSet::new();
    for &(phys, len) in runs {
        let (first, end) = (phys & !(unit - 1), (phys + len + unit - 1) & !(unit - 1));
        out.extend((first..end).step_by(FRAME as usize));
    }
    out
}

fn frames(runs: &[(u64, u64)]) -> BTreeSet<u64> {
    runs.iter().flat_map(|&(p, l)| (p..p + l).step_by(FRAME as usize)).collect()
}

#[test]
fn an_admitted_surface_never_shares_a_leaf_with_a_foreign_frame() {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = |m: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % m
    };
    for _ in 0..4000 {
        let mut runs: Vec<(u64, u64)> = Vec::new();
        let mut at = next(64) * FRAME;
        for _ in 0..1 + next(4) {
            let len = (1 + next(9)) * FRAME;
            runs.push((at, len));
            at += len + (1 + next(9)) * FRAME;
        }
        let only_ours = reached(&runs, DART) == frames(&runs);
        assert_eq!(whole_units(&runs, DART), only_ours, "{runs:x?}");
    }
}
