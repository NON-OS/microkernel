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
//! Every weight format Tide reads dequantizes as llama.cpp reference
//! does, bit for bit, on the blocks of golden/ (golden/make_quants.py made
//! them with gguf-py reference dequantizers): the formats stock K_M and
//! K_S files mix, Q4_0, Q5_0, Q5_1, Q8_0, Q4_K, Q5_K and Q6_K, and the
//! low-bit Q2_K and Q3_K the largest models' mixes use, and IQ4_NL, which
//! those mixes keep for rows that are not whole 256-value blocks.

use tide_engine::quant::{dequantize_row, GgmlType};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// Each block of a golden file, with the f32 bits the reference gave it.
fn golden(text: &str) -> Vec<(Vec<u8>, Vec<u32>)> {
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    lines
        .chunks_exact(2)
        .map(|p| {
            let block = hex(p[0].strip_prefix("block ").unwrap());
            let values = p[1].strip_prefix("values ").unwrap();
            (block, values.split(' ').map(|v| u32::from_str_radix(v, 16).unwrap()).collect())
        })
        .collect()
}

fn check(ty: GgmlType, text: &str) {
    let blocks = golden(text);
    assert_eq!(blocks.len(), 3, "{ty:?}");
    let (per, bytes) = ty.block();
    for (i, (block, want)) in blocks.iter().enumerate() {
        assert_eq!((block.len(), want.len()), (bytes, per), "{ty:?} block {i}");
        let mut got = vec![0f32; per];
        dequantize_row(ty, block, &mut got);
        let got: Vec<u32> = got.iter().map(|v| v.to_bits()).collect();
        assert_eq!(&got, want, "{ty:?} block {i}");
    }
    // The blocks laid end to end are a row, read the same.
    let row: Vec<u8> = blocks.iter().flat_map(|b| b.0.clone()).collect();
    let mut got = vec![0f32; 3 * per];
    dequantize_row(ty, &row, &mut got);
    let want: Vec<u32> = blocks.iter().flat_map(|b| b.1.clone()).collect();
    assert_eq!(got.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "{ty:?} row");
}

#[test]
fn the_new_formats_read_as_llama_cpp_reads_them() {
    check(GgmlType::Q4_0, include_str!("../../golden/q4_0.txt"));
    check(GgmlType::Q5_1, include_str!("../../golden/q5_1.txt"));
    check(GgmlType::Q5K, include_str!("../../golden/q5_k.txt"));
    check(GgmlType::Q2K, include_str!("../../golden/q2_k.txt"));
    check(GgmlType::Q3K, include_str!("../../golden/q3_k.txt"));
    check(GgmlType::IQ4NL, include_str!("../../golden/iq4_nl.txt"));
}

#[test]
fn the_formats_already_read_still_read_as_llama_cpp_reads_them() {
    check(GgmlType::Q8_0, include_str!("../../golden/q8_0.txt"));
    check(GgmlType::Q5_0, include_str!("../../golden/q5_0.txt"));
    check(GgmlType::Q4K, include_str!("../../golden/q4_k.txt"));
    check(GgmlType::Q6K, include_str!("../../golden/q6_k.txt"));
}

#[test]
fn ggml_numbers_and_sizes() {
    for (code, ty, per, bytes) in [
        (2, GgmlType::Q4_0, 32, 18),
        (7, GgmlType::Q5_1, 32, 24),
        (13, GgmlType::Q5K, 256, 176),
        (10, GgmlType::Q2K, 256, 84),
        (11, GgmlType::Q3K, 256, 110),
        (20, GgmlType::IQ4NL, 32, 18),
    ] {
        assert_eq!(GgmlType::from_u32(code), Some(ty));
        assert_eq!((ty.code(), ty.block()), (code, (per, bytes)));
    }
    assert_eq!(GgmlType::from_u32(3), None, "Q4_1 is not read");
}
