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
//! The header as a whole: metadata, tensor table and where data begins.

use super::cursor::{Cursor, GgufError};
use super::tensor::TensorInfo;
use super::value::Value;
use alloc::vec::Vec;
use core::ops::Range;

const MAGIC: u32 = 0x4655_4747; // "GGUF"
const DEFAULT_ALIGNMENT: u64 = 32;

pub struct Gguf {
    /// The file bytes up to the data section; every range points here.
    pub(super) head: Vec<u8>,
    pub(super) meta: Vec<(Range<usize>, Value)>,
    /// The whole bytes of each metadata entry, key, type and value, in order.
    pub(super) entries: Vec<Range<usize>>,
    pub tensors: Vec<TensorInfo>,
    pub data_start: u64,
}

impl Gguf {
    /// Parses the header from the first bytes of the file. `Short` asks for more:
    /// the tokenizer alone can take megabytes.
    pub fn parse(bytes: &[u8]) -> Result<Gguf, GgufError> {
        let mut c = Cursor { bytes, at: 0 };
        if c.u32()? != MAGIC {
            return Err(GgufError::BadMagic);
        }
        match c.u32()? {
            2 | 3 => {}
            v => return Err(GgufError::UnsupportedVersion(v)),
        }
        let n_tensors = c.u64()?;
        let n_meta = c.u64()?;
        let (mut meta, mut entries) = (Vec::new(), Vec::new());
        for _ in 0..n_meta {
            let start = c.at;
            let key = c.string()?;
            let kind = Value::read_kind(&mut c)?;
            meta.push((key, Value::read(&mut c, kind)?));
            entries.push(start..c.at);
        }
        let mut tensors = Vec::new();
        for _ in 0..n_tensors {
            tensors.push(TensorInfo::read(&mut c)?);
        }
        let mut file = Gguf { head: bytes[..c.at].to_vec(), meta, entries, tensors, data_start: 0 };
        let align = match file.get(b"general.alignment") {
            Some(Value::Int(a)) if *a > 0 && (*a as u64).is_power_of_two() => *a as u64,
            None => DEFAULT_ALIGNMENT,
            Some(_) => return Err(GgufError::Malformed),
        };
        let data_start = (c.at as u64).div_ceil(align) * align;
        for t in file.tensors.iter_mut() {
            if t.offset % align != 0 {
                return Err(GgufError::Malformed);
            }
            t.offset = t.offset.checked_add(data_start).ok_or(GgufError::Malformed)?;
        }
        file.data_start = data_start;
        Ok(file)
    }

    pub(super) fn get(&self, key: &[u8]) -> Option<&Value> {
        self.meta.iter().find(|(k, _)| self.head.get(k.clone()) == Some(key)).map(|(_, v)| v)
    }
}
