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
//! The GGUF reader on files written here byte by byte.

use crate::build::{gguf, Meta, Tensor, ALIGN};
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::quant::GgmlType;

fn file() -> Vec<u8> {
    let tensors = [
        Tensor { name: "a".into(), dims: vec![32, 3], ty: 8, data: vec![1; 34 * 3] },
        Tensor { name: "b.weight".into(), dims: vec![5], ty: 0, data: vec![2; 20] },
    ];
    let meta = [
        ("general.architecture", Meta::Str("qwen3")),
        ("qwen3.block_count", Meta::U32(28)),
        ("qwen3.rope.freq_base", Meta::F32(1e6)),
    ];
    gguf(&meta, &tensors)
}

#[test]
fn reads_metadata_and_tensors() {
    let bytes = file();
    let g = Gguf::parse(&bytes).unwrap();
    assert_eq!(g.str(b"general.architecture"), Ok(&b"qwen3"[..]));
    assert_eq!(g.u32(&g.arch_key(b"block_count").unwrap()), Ok(28));
    assert_eq!(g.f32(b"qwen3.rope.freq_base"), Ok(1e6));
    assert_eq!(g.u32(b"qwen3.nothing"), Err(GgufError::Missing));
    let a = g.tensor(b"a").unwrap();
    assert_eq!((a.ty, a.row_len(), a.rows(), a.bytes), (GgmlType::Q8_0, 32, 3, 102));
    assert_eq!(g.data_start % ALIGN as u64, 0);
    assert_eq!(&bytes[a.offset as usize..][..a.bytes as usize], &[1; 102][..]);
    let b = g.tensor(b"b.weight").unwrap();
    assert_eq!(b.offset, g.data_start + 128, "the second tensor starts on the next aligned offset");
    assert_eq!(bytes[b.offset as usize], 2);
}

#[test]
fn a_short_read_asks_for_more() {
    let bytes = file();
    let g = Gguf::parse(&bytes).unwrap();
    for cut in [0, 3, 23, 40, g.data_start as usize - 40] {
        assert_eq!(Gguf::parse(&bytes[..cut]).err(), Some(GgufError::Short), "cut at {cut}");
    }
    assert!(Gguf::parse(&bytes[..g.data_start as usize]).is_ok(), "the header alone is enough");
}

#[test]
fn refusals() {
    let mut bytes = file();
    bytes[0] = b'X';
    assert_eq!(Gguf::parse(&bytes).err(), Some(GgufError::BadMagic));
    let mut bytes = file();
    bytes[4] = 9;
    assert_eq!(Gguf::parse(&bytes).err(), Some(GgufError::UnsupportedVersion(9)));
    let bad_type = [Tensor { name: "q".into(), dims: vec![32], ty: 99, data: vec![0; 34] }];
    assert_eq!(Gguf::parse(&gguf(&[], &bad_type)).err(), Some(GgufError::UnknownTensorType(99)));
    let ragged = [Tensor { name: "q".into(), dims: vec![33], ty: 8, data: vec![0; 34] }];
    assert_eq!(
        Gguf::parse(&gguf(&[], &ragged)).err(),
        Some(GgufError::Malformed),
        "not whole blocks"
    );
}
