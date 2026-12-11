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

//! The checkpoint rule in all four regions: the row a region last
//! compression writes, whose rate lanes the root or tag pin reads.
//!
//! The STARK project `checkpoint_test`, over this circuit. Every cell the
//! per-row rules read on a checkpoint row and its successor, changed alone, is
//! refused. And a checkpoint made to show a digest its walk never reached is
//! refused in every region: a wrong sibling below it with the true root shown,
//! or, in the single-compression tag region, a chosen digest.

mod root_contract;

use stark_proofs::crypto::stark::air::Air;
use stark_proofs::crypto::stark::field::Fp;

use super::satisfy::{honest, violation};

const WIDTH: usize = 8;
const RATE: usize = 4;

/// Return the kind and row selected by each checkpoint periodic column.
fn checkpoint_rows(
    air: &impl Air,
    map: &[(usize, usize, usize, usize, usize)],
) -> Vec<(usize, usize)> {
    let cols = air.periodic_columns();
    let mut out = Vec::new();
    // The four chains; the padding region has no checkpoint.
    for (k, &(first, slots, ..)) in map.iter().enumerate().take(4) {
        let region = &cols[k];
        let checkpoint = &cols[first + slots - 1];
        assert_eq!(region.len(), checkpoint.len());
        for (row, (&active, &selected)) in
            region.iter().zip(checkpoint).take(region.len().saturating_sub(1)).enumerate()
        {
            if active == Fp::ONE && selected == Fp::ONE {
                out.push((k, row));
            }
        }
    }
    out
}

#[test]
fn every_region_has_one_checkpoint() {
    let (b, _) = honest();
    let map = b.wired.wired().kind_map();
    let rows = checkpoint_rows(&b.wired, &map);
    let kinds: Vec<usize> = rows.iter().map(|&(k, _)| k).collect();
    assert_eq!(kinds, vec![0, 1, 2, 3], "one checkpoint per region, in kind order: {rows:?}");
}

#[test]
fn every_checkpoint_cell_changed_alone_is_refused() {
    let (b, t) = honest();
    let air = &b.wired;
    let w = air.trace_width();
    let map = air.wired().kind_map();
    let per_row = (WIDTH + 1 + RATE + 2 * WIDTH).min(w);
    let mut free = Vec::new();
    let mut checked = 0usize;
    for (k, r) in checkpoint_rows(air, &map) {
        for row in [r, r + 1] {
            for c in 0..per_row {
                let mut x = t.clone();
                x[row * w + c] =
                    if c == WIDTH { Fp::ONE - x[row * w + c] } else { x[row * w + c] + Fp::ONE };
                if violation(air, &x).is_none() {
                    free.push((k, row, c));
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 4 * 2 * per_row);
    assert!(free.is_empty(), "checkpoint cells left free: {free:?}");
}
