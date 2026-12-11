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
//! Headers the fuzzer found or that sit at the edge of the format: each is
//! refused as Malformed rather than panicking or wrapping.

use crate::build::{gguf, Meta, Tensor};
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::quant::GgmlType;

fn one(dims: Vec<u64>, ty: u32) -> Vec<u8> {
    gguf(&[], &[Tensor { name: "t".into(), dims, ty, data: vec![] }])
}

/// The header of `one`, the offset field of its tensor set to `offset`.
fn at_offset(offset: u64) -> Vec<u8> {
    let mut b = one(vec![256], 12);
    // magic, version, two counts, then the name, n_dims, one dim, type.
    let field = 4 + 4 + 8 + 8 + (8 + 1) + 4 + 8 + 4;
    b[field..field + 8].copy_from_slice(&offset.to_le_bytes());
    b
}

#[test]
fn a_row_whose_bytes_overflow_is_refused() {
    // An f32 row of 2^62 values: 2^64 bytes.
    let n = 1u64 << 62;
    assert_eq!(GgmlType::F32.row_bytes(n), None);
    assert_eq!(GgmlType::F32.row_bytes(n - 1), Some((n - 1) * 4));
    let parsed = Gguf::parse(&one(vec![n], 0));
    assert_eq!(parsed.err(), Some(GgufError::Malformed));
}

#[test]
fn a_zero_dimension_is_refused() {
    for dims in [vec![0], vec![256, 0], vec![256, 4, 0]] {
        assert_eq!(Gguf::parse(&one(dims, 12)).err(), Some(GgufError::Malformed));
    }
}

#[test]
fn a_tensor_ending_past_u64_is_refused() {
    assert!(Gguf::parse(&at_offset(0)).is_ok());
    let last = u64::MAX - u64::MAX % 32 - 64;
    assert_eq!(Gguf::parse(&at_offset(last)).err(), Some(GgufError::Malformed));
}

#[test]
fn a_key_or_tensor_named_twice_is_refused() {
    let t = |name: &str| Tensor { name: name.into(), dims: vec![256], ty: 12, data: vec![] };
    let twice = [("a", Meta::U32(1)), ("a", Meta::Str("x"))];
    assert_eq!(Gguf::parse(&gguf(&twice, &[])).err(), Some(GgufError::Malformed));
    assert_eq!(Gguf::parse(&gguf(&[], &[t("w"), t("w")])).err(), Some(GgufError::Malformed));
    assert!(Gguf::parse(&gguf(&twice[..1], &[t("w"), t("v")])).is_ok());
}
