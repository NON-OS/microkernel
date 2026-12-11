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
//! tide-roofline [MIB]: Roofline 80 (T16) on this machine. Decoding reads
//! every weight once a token, so the limit of a kernel is how fast the machine
//! reads memory. This measures that limit, every thread summing its own
//! share of an MIB-MiB buffer (512 by default, far past any cache), then
//! each kernel class one-row kernels on MIB-MiB matrices of Q8_0, Q4_K
//! and Q6_K, every thread taking its own rows, as a decoding wave does.
//! Each is the best of TRIES, in GB/s of weights read and as a share of
//! the limit. The best class of the machine, the one Tide runs, must reach 80%
//! on every format; the exit status is 1 if it does not.

use std::time::Instant;
use tide_bench::{blocks, class_named};
use tide_engine::kernels::Kernels;
use tide_engine::quant::{Act, GgmlType};

const COLS: usize = 4096;
const TRIES: usize = 3;
const BAR: f64 = 0.80;
const CLASSES: [&str; 8] = ["scalar", "avx2", "avx512", "vnni", "amx", "neon", "dot", "sme"];
const TYPES: [(GgmlType, &str); 3] =
    [(GgmlType::Q8_0, "Q8_0"), (GgmlType::Q4K, "Q4_K"), (GgmlType::Q6K, "Q6_K")];

/// The best of TRIES runs of `work` over `n` threads, each given its share
/// of `parts`, in seconds.
fn best<T: Sync>(parts: &[T], n: usize, work: impl Fn(&[T]) + Sync) -> f64 {
    let per = parts.len().div_ceil(n);
    (0..TRIES)
        .map(|_| {
            let t = Instant::now();
            std::thread::scope(|s| parts.chunks(per).for_each(|p| drop(s.spawn(|| work(p)))));
            t.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Bytes a second every thread reading its share of `m` once.
fn bandwidth(m: &[u8], n: usize) -> f64 {
    // SAFETY: every bit pattern is a valid [u64; 8], and align_to hands back
    // only the middle part that is aligned for it.
    let (_, words, _) = unsafe { m.align_to::<[u64; 8]>() };
    let secs = best(words, n, |w| {
        let sum = w.iter().fold([0u64; 8], |mut a, x| {
            a.iter_mut().zip(x).for_each(|(a, x)| *a = a.wrapping_add(*x));
            a
        });
        std::hint::black_box(sum);
    });
    (words.len() * 64) as f64 / secs
}

/// Bytes of weights a second `k` reads with every thread on its own rows.
fn kernel(k: &Kernels, ty: GgmlType, m: &[u8], n: usize) -> f64 {
    let x: Vec<f32> = (0..COLS).map(|i| ((i * 37 % 101) as f32 - 50.0) / 25.0).collect();
    let act = Act::quantize(ty, &x);
    let rows: Vec<&[u8]> = m.chunks_exact(row_bytes(ty)).collect();
    let secs = best(&rows, n, |rs| {
        std::hint::black_box(rs.iter().map(|r| act.dot(k, r)).sum::<f32>());
    });
    (rows.len() * row_bytes(ty)) as f64 / secs
}

fn row_bytes(ty: GgmlType) -> usize {
    let (per, bytes) = ty.block();
    COLS / per * bytes
}

fn main() {
    let mib: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(512);
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    let ours = tide_bench::best().class;
    let mut under = Vec::new();
    println!("tide-roofline: {n} threads, {mib} MiB a matrix; Tide runs {ours:?} here");
    for (ty, name) in TYPES {
        let values = (mib << 20) / row_bytes(ty) * COLS;
        let m = blocks(ty, values, 7);
        let limit = bandwidth(&m, n);
        println!("{name}: memory reads {:.1} GB/s", limit / 1e9);
        for class in CLASSES {
            let Some(k) = class_named(class).and_then(tide_bench::table) else { continue };
            let got = kernel(k, ty, &m, n);
            let share = got / limit;
            println!("  {class:<8} {:>7.1} GB/s  {:>5.1}%", got / 1e9, share * 100.0);
            if k.class == ours && share < BAR {
                under.push(format!("{class} {name} {:.1}%", share * 100.0));
            }
        }
    }
    match under.is_empty() {
        true => println!("Roofline 80: passed on {ours:?}"),
        false => {
            println!("Roofline 80: under 80% on {ours:?}: {}", under.join(", "));
            std::process::exit(1);
        }
    }
}
