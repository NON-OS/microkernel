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
//! tide-kernels: each CPU class dot-product kernels timed on rows of the
//! shapes Qwen3-0.6B multiplies (1024 values, 3072 rows), the matrix small
//! enough to stay in cache, so the time is the kernel. Prints one row
//! per class: millions of weights per second for Q8_0, Q4_K and Q6_K, the
//! best of five runs. Then the same matrix against a wave of 128
//! activations, sixteen rows at a time as a matmul task takes them (tiled
//! where the class tiles): millions of weight-activation products a second.

use std::time::Instant;
use tide_bench::class_named;
use tide_engine::kernels::{pack, Kernels, TILE_ROWS};
use tide_engine::quant::{f32_to_f16, Act, GgmlType};

const COLS: usize = 1024;
const ROWS: usize = 3072;
const PASSES: usize = 10;
const TRIES: usize = 5;

/// Bytes that read as blocks of `ty` with small, finite scales.
fn matrix(ty: GgmlType, seed: u64) -> Vec<u8> {
    let (per, bytes) = ty.block();
    let mut s = seed;
    let mut next = || {
        s = tide_engine::sample::splitmix64(s);
        s as u8
    };
    let mut m: Vec<u8> = (0..ROWS * COLS / per * bytes).map(|_| next()).collect();
    let scale = f32_to_f16(0.001).to_le_bytes();
    let scale_at: &[usize] = match ty {
        GgmlType::Q8_0 => &[0],
        GgmlType::Q4K => &[0, 2],
        _ => &[208],
    };
    for block in m.chunks_exact_mut(bytes) {
        scale_at.iter().for_each(|at| block[*at..*at + 2].copy_from_slice(&scale));
    }
    m
}

fn time(k: &Kernels, ty: GgmlType) -> f64 {
    let m = matrix(ty, 7);
    let x: Vec<f32> = (0..COLS).map(|i| ((i * 37 % 101) as f32 - 50.0) / 25.0).collect();
    let act = Act::quantize(ty, &x);
    let row = m.len() / ROWS;
    // The best of several runs: a shared machine only ever slows one down.
    let best = (0..TRIES)
        .map(|_| {
            let t = Instant::now();
            for _ in 0..PASSES {
                std::hint::black_box(m.chunks_exact(row).map(|r| act.dot(k, r)).sum::<f32>());
            }
            t.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min);
    (PASSES * ROWS * COLS) as f64 / best / 1e6
}

const WAVE: usize = 128;

fn time_wave(k: &Kernels, ty: GgmlType) -> f64 {
    let m = matrix(ty, 7);
    let acts: Vec<Act> = (0..WAVE)
        .map(|a| {
            let x: Vec<f32> =
                (0..COLS).map(|i| ((i * 37 + a * 11) % 101) as f32 / 25.0 - 2.0).collect();
            Act::quantize(ty, &x)
        })
        .collect();
    let Some((kind, rows)) = Act::rows(&acts) else { return 0.0 };
    let row = m.len() / ROWS;
    let mut out = vec![0f32; TILE_ROWS * WAVE];
    let best = (0..TRIES)
        .map(|_| {
            let t = Instant::now();
            // Packed once per matmul, as `forward::matmul` packs it.
            let packed = pack(&rows, COLS);
            for task in m.chunks_exact(TILE_ROWS * row) {
                k.rows16(kind, task, row, &rows, &packed, &mut out);
                std::hint::black_box(&out);
            }
            t.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min);
    (ROWS * COLS * WAVE) as f64 / best / 1e6
}

const CLASSES: [&str; 8] = ["scalar", "avx2", "avx512", "vnni", "amx", "neon", "dot", "sme"];
const TYPES: [GgmlType; 3] = [GgmlType::Q8_0, GgmlType::Q4K, GgmlType::Q6K];

fn table(head: &str, f: fn(&Kernels, GgmlType) -> f64) {
    println!("class      {head}");
    for name in CLASSES {
        let Some(k) = class_named(name).and_then(tide_bench::table) else {
            println!("{name:<10} not on this CPU");
            continue;
        };
        let q = TYPES.map(|ty| f(k, ty));
        println!("{name:<10} {:>9.0}   {:>9.0}   {:>9.0}", q[0], q[1], q[2]);
    }
}

fn main() {
    table("Q8_0 Mw/s   Q4_K Mw/s   Q6_K Mw/s   (one thread, one row at a time)", time);
    table("Q8_0 M/s    Q4_K M/s    Q6_K M/s    (one thread, 128 activations)", time_wave);
}
