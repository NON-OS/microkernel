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
//! tide-sme-check: the tiled products of the SME class held bit for bit to the
//! those of dot-product class, on the SME unit of the machine (macOS on an M4 or M5,
//! or Linux with SME), for Q8_0, Q4_K and Q6_K at batches of 16, 32 and 64
//! activations. Prints each format count of differing outputs and the
//! first difference; exits 1 on any difference, 2 when SME is not here.

use tide_bench::{blocks, class_named, table};
use tide_engine::kernels::{pack, TILE_ROWS};
use tide_engine::quant::{Act, GgmlType};

const COLS: usize = 1024;
const ROWS: usize = 4 * TILE_ROWS;

fn main() {
    let (Some(dot), Some(sme)) =
        (class_named("dot").and_then(table), class_named("sme").and_then(table))
    else {
        eprintln!("tide-sme-check: no sme class on this CPU (or no dot)");
        std::process::exit(2);
    };
    let mut differ = 0;
    for ty in [GgmlType::Q8_0, GgmlType::Q4K, GgmlType::Q6K] {
        for wave in [16usize, 32, 64] {
            let m = blocks(ty, ROWS * COLS, 7);
            let acts: Vec<Act> = (0..wave)
                .map(|a| {
                    let x: Vec<f32> =
                        (0..COLS).map(|i| ((i * 37 + a * 11) % 101) as f32 / 25.0 - 2.0).collect();
                    Act::quantize(ty, &x)
                })
                .collect();
            let Some((kind, rows)) = Act::rows(&acts) else { continue };
            let packed = pack(&rows, COLS);
            let row_bytes = m.len() / ROWS;
            let (mut a, mut b) = (vec![0f32; ROWS * wave], vec![0f32; ROWS * wave]);
            dot.rows(kind, &m, row_bytes, &rows, &packed, &mut a);
            sme.rows(kind, &m, row_bytes, &rows, &packed, &mut b);
            let bad: Vec<usize> =
                (0..a.len()).filter(|&i| a[i].to_bits() != b[i].to_bits()).collect();
            print!("{ty:?} x{wave}: {} of {} differ", bad.len(), a.len());
            if let Some(&i) = bad.first() {
                print!("; first at row {} act {}: dot {} sme {}", i / wave, i % wave, a[i], b[i]);
            }
            println!();
            differ += bad.len();
        }
    }
    println!(
        "{}",
        if differ == 0 { "sme against dot: bit-identical" } else { "sme against dot: DIFFER" }
    );
    std::process::exit(i32::from(differ != 0));
}
