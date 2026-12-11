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

//! Reject a checkpoint digest that differs from the computed root.

use stark_proofs::crypto::stark::air::Air;
use stark_proofs::crypto::stark::field::Fp;

use super::{checkpoint_rows, honest, violation, RATE, WIDTH};

/// Re-fill a region from `from` to its last live row so every transition holds
/// after a cell was changed: the squares from the state of each row, then the next
/// row state from the transition residual.
fn refill(air: &impl Air, t: &mut [Fp], per: &[Vec<Fp>], from: usize, last_live: usize) {
    let w = air.trace_width();
    let sq = WIDTH + 1 + RATE;
    for r in from..=last_live + 1 {
        for j in 0..WIDTH {
            let x2 = t[r * w + j] * t[r * w + j];
            t[r * w + sq + j] = x2;
            t[r * w + sq + WIDTH + j] = x2 * x2;
        }
        if r > last_live {
            break;
        }
        let p: Vec<Fp> = per.iter().map(|c| c[r]).collect();
        let out = air.transition(&t[r * w..(r + 2) * w], &p);
        for j in 0..WIDTH {
            t[(r + 1) * w + j] = t[(r + 1) * w + j] - out[j];
        }
    }
}

#[test]
fn a_checkpoint_showing_an_unwalked_digest_is_refused_in_every_region() {
    let (b, t0) = honest();
    let air = &b.wired;
    let per = air.periodic_columns();
    let map = air.wired().kind_map();
    let w = air.trace_width();
    let mut accepted = Vec::new();
    let mut below = 0usize;
    for (k, r) in checkpoint_rows(air, &map) {
        let (first, ..) = map[k];
        let slot = first + WIDTH;
        let op = first + WIDTH + 1;
        let mut last_live = r;
        while per[k][last_live + 1] == Fp::ONE {
            last_live += 1;
        }
        let mut s = r;
        let srow = loop {
            if s == 0 || per[k][s - 1] != Fp::ONE || per[op][s - 1] == Fp::ONE {
                break None;
            }
            s -= 1;
            if per[slot][s] == Fp::ONE {
                break Some(s);
            }
        };
        let mut t = t0.clone();
        let digest: Vec<Fp> = t[(r + 1) * w..(r + 1) * w + RATE].to_vec();
        let shown: Vec<Fp> = match srow {
            Some(srow) => {
                below += 1;
                t[srow * w + WIDTH + 1] = t[srow * w + WIDTH + 1] + Fp::ONE;
                refill(air, &mut t, &per, srow, last_live);
                assert_ne!(
                    t[(r + 1) * w..(r + 1) * w + RATE],
                    digest[..],
                    "the wrong sibling moved nothing"
                );
                digest
            }
            None => digest.iter().map(|d| *d + Fp::ONE).collect(),
        };
        t[r * w + WIDTH] = Fp::ONE;
        for c in 0..RATE {
            t[r * w + WIDTH + 1 + c] = shown[c];
        }
        refill(air, &mut t, &per, r, last_live);
        if violation(air, &t).is_none() {
            accepted.push((k, r));
        }
    }
    assert_eq!(
        below, 3,
        "the bootloader, kernel and device regions have a sibling below their checkpoint"
    );
    assert!(accepted.is_empty(), "unwalked digests accepted at {accepted:?}");
}
