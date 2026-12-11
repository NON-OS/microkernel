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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! The product limits of one core, for each x86 class the CPU runs: the
//! clock, and the product sequence of the class run back to back
//! (`tide_bench::peak`), in billions of byte products a second and per
//! cycle. `tide-kernels` gives what each kernel reaches against them.

#[cfg(target_arch = "x86_64")]
fn main() {
    use tide_bench::{peak, peak_amx};
    let hz = (0..3).map(|_| peak::hz()).fold(0.0, f64::max);
    println!("tide-peak: one core at {:.2} GHz (dependent multiplies)", hz / 1e9);
    let best = |f: &dyn Fn() -> f64| (0..3).map(|_| f()).fold(0.0, f64::max);
    let x86 = |f: &str| {
        std::arch::is_x86_feature_detected!("avx2") && f == "avx2"
            || std::arch::is_x86_feature_detected!("avx512bw") && f == "avx512"
            || std::arch::is_x86_feature_detected!("avx512vnni") && f == "vnni"
    };
    let avx2 = x86("avx2").then(|| {
        // SAFETY: the CPU has AVX2, as `x86` found.
        best(&|| unsafe { peak::avx2() })
    });
    let avx512 = x86("avx512").then(|| {
        // SAFETY: the CPU has AVX-512F and BW, as `x86` found.
        best(&|| unsafe { peak::avx512() })
    });
    let vnni = x86("vnni").then(|| {
        // SAFETY: the CPU has AVX-512 VNNI, as `x86` found.
        best(&|| unsafe { peak::vnni() })
    });
    let amx = (0..5).filter_map(|_| peak_amx::amx()).reduce(f64::max);
    let rows = [("avx2", avx2), ("avx512", avx512), ("vnni", vnni), ("amx", amx)];
    println!("class      G products/s   products/cycle");
    for (name, rate) in rows {
        match rate {
            Some(r) => println!("{name:<10} {:>12.1}   {:>14.1}", r / 1e9, r / hz),
            None => println!("{name:<10} not on this CPU"),
        }
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn main() {
    println!("tide-peak: the x86 classes only");
}
