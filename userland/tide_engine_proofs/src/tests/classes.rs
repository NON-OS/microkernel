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
//! Every class this CPU runs gives the bits of the scalar class, kernel by
//! kernel, on random rows whose block counts leave every kind of tail.

use crate::quants::{k_blocks, q5_0, q8_0};
use crate::rng::Rng;
use tide_engine::kernels::{Kernels, SCALAR};
use tide_engine::quant::{f32_to_f16, Act, GgmlType};
use tide_engine::CpuClass;

fn each_class(check: impl Fn(&Kernels)) -> usize {
    let mut ran = 0;
    for class in CpuClass::ALL {
        if let Some(k) = crate::cpu::table(*class) {
            check(k);
            ran += 1;
        }
    }
    ran
}

#[test]
fn quantized_rows() {
    let mut r = Rng(21);
    for blocks in [1usize, 7, 8, 9, 17, 64] {
        let n = 32 * blocks;
        let x = r.floats(n, 3.0);
        let row = q8_0(&r.floats(n, 0.7));
        let act = Act::quantize(GgmlType::Q8_0, &x);
        let want = act.dot(&SCALAR, &row).to_bits();
        each_class(|k| assert_eq!(act.dot(k, &row).to_bits(), want, "{:?} Q8_0 {blocks}", k.class));
        let five: Vec<u8> = r.bytes(n).iter().map(|b| b % 32).collect();
        let row = q5_0(&five, 0.003);
        let act = Act::quantize(GgmlType::Q5_0, &x);
        let want = act.dot(&SCALAR, &row).to_bits();
        each_class(|k| assert_eq!(act.dot(k, &row).to_bits(), want, "{:?} Q5_0 {blocks}", k.class));
    }
    for (ty, block, d_at) in
        [(GgmlType::Q4K, 144, &[0usize, 2][..]), (GgmlType::Q6K, 210, &[208][..])]
    {
        for supers in [1usize, 2, 5] {
            let n = 256 * supers;
            let row = k_blocks(&mut r, n, block, d_at);
            let act = Act::quantize(ty, &r.floats(n, 2.0));
            let want = act.dot(&SCALAR, &row).to_bits();
            each_class(|k| {
                assert_eq!(act.dot(k, &row).to_bits(), want, "{:?} {ty:?} {supers}", k.class)
            });
        }
    }
}

#[test]
fn extreme_weights_do_not_saturate() {
    // -128 weights against +-127 activations: the largest pair sums the
    // byte multiplies can meet.
    let row: Vec<u8> =
        (0..4).flat_map(|_| f32_to_f16(0.01).to_le_bytes().into_iter().chain([0x80; 32])).collect();
    let x: Vec<f32> = (0..128).map(|i| if i % 3 == 0 { -1.0 } else { 1.0 }).collect();
    let act = Act::quantize(GgmlType::Q8_0, &x);
    let want = act.dot(&SCALAR, &row).to_bits();
    each_class(|k| assert_eq!(act.dot(k, &row).to_bits(), want, "{:?}", k.class));
    // Q5_0 extremes, -16 and 15, every fifth bit set and clear.
    let five: Vec<u8> = (0..128).map(|i| if i % 2 == 0 { 0 } else { 31 }).collect();
    let row = q5_0(&five, 0.01);
    let act = Act::quantize(GgmlType::Q5_0, &x);
    let want = act.dot(&SCALAR, &row).to_bits();
    each_class(|k| assert_eq!(act.dot(k, &row).to_bits(), want, "{:?} Q5_0", k.class));
}

#[test]
fn dot8_and_widen() {
    let mut r = Rng(22);
    for n in [1usize, 7, 8, 13, 64, 128, 131] {
        let (a, b) = (r.floats(n, 4.0), r.floats(n, 4.0));
        let want = SCALAR.dot8(&a, &b).to_bits();
        let h: Vec<u16> = r.floats(n, 100.0).iter().map(|v| f32_to_f16(*v)).collect();
        let mut wide = vec![0f32; n];
        SCALAR.widen(&h, &mut wide);
        let ran = each_class(|k| {
            assert_eq!(k.dot8(&a, &b).to_bits(), want, "{:?} dot8 {n}", k.class);
            let mut got = vec![0f32; n];
            k.widen(&h, &mut got);
            assert_eq!(got, wide, "{:?} widen {n}", k.class);
        });
        assert!(ran >= 1);
    }
}

#[test]
#[cfg(target_arch = "aarch64")]
fn aarch64_tables_are_offered() {
    let dot = std::arch::is_aarch64_feature_detected!("dotprod");
    assert!(crate::cpu::table(CpuClass::ArmNeon).is_some());
    assert_eq!(crate::cpu::table(CpuClass::ArmDot).is_some(), dot);
    let want = if dot { CpuClass::ArmDot } else { CpuClass::ArmNeon };
    assert_eq!(tide_engine::kernels::best().class, want);
}

/// The class engine.tide runs is the widest this CPU and its OS offer:
/// AMX where granted, then VNNI, then AVX-512, then AVX2. A guest with the
/// AVX-512 state on (XCR0 bits 5 to 7) ran AVX2 while AVX2 was preferred.
#[test]
#[cfg(target_arch = "x86_64")]
fn x86_runs_its_widest_class() {
    let offered = |c| crate::cpu::table(c).is_some();
    let want = [CpuClass::X86Amx, CpuClass::X86Vnni, CpuClass::X86Avx512, CpuClass::X86V3]
        .into_iter()
        .find(|c| offered(*c))
        .unwrap_or(CpuClass::Scalar);
    assert_eq!(tide_engine::kernels::best().class, want);
}
