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

//! Gguf::parse over any bytes, then every reader the engine runs on a
//! header: the typed reads of the metadata, every string and i32 array, the
//! model shape and its tensors by name. Each refuses instead of
//! panicking. A header it takes keeps what the readers rely on: every
//! the bytes of tensor begin in the data section, aligned, and end inside u64,
//! and the header parsed from fewer bytes asks for more. Unless the first
//! the low three bits of byte are all set, the magic and version are stamped
//! over the input, so the counts and entries are what varies.

#![no_main]

use libfuzzer_sys::fuzz_target;
use tide_engine::gguf::{Gguf, GgufError, Value, ValueKind};
use tide_engine::model::{ranges, Config, ModelRefs};

fn stamped(input: &[u8]) -> Vec<u8> {
    let mut b = input.to_vec();
    b.resize(b.len().max(8), 0);
    b[..4].copy_from_slice(b"GGUF");
    b[4..8].copy_from_slice(&3u32.to_le_bytes());
    b
}

fuzz_target!(|input: &[u8]| {
    let raw = input.first().is_some_and(|x| x & 7 == 7);
    let bytes = if raw { input.to_vec() } else { stamped(input) };
    let Ok(g) = Gguf::parse(&bytes) else { return };
    let head = g.head_len();
    assert!(head <= bytes.len() && g.data_start >= head as u64);
    assert_eq!(Gguf::parse(&bytes[..head - 1]).err(), Some(GgufError::Short));
    for t in &g.tensors {
        assert!(t.offset >= g.data_start);
        assert!(t.offset.checked_add(t.bytes).is_some());
        let _ = (g.tensor_name(t), t.row_len(), t.rows());
    }
    for (key, value) in g.metadata() {
        let _ = (g.int(key), g.u32(key), g.bool(key), g.f32(key), g.str(key));
        match value {
            Value::Array { kind: ValueKind::Str, len, .. } => {
                assert_eq!(g.strings(key).map(Iterator::count).ok(), Some(*len as usize));
            }
            Value::Array { kind: ValueKind::I32, len, .. } => {
                assert_eq!(g.i32s(key).map(Iterator::count).ok(), Some(*len as usize));
            }
            _ => {}
        }
    }
    let Ok(cfg) = Config::read(&g) else { return };
    let Ok(refs) = ModelRefs::read(&g, &cfg) else { return };
    let all = [refs.embd, refs.out_norm, refs.output];
    for (start, end) in ranges(&all) {
        assert!(start <= end);
    }
    for t in all {
        assert!(t.rows > 0 && t.end() >= t.offset);
    }
});
