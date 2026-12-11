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
//! Typed reads of the metadata and the tensor table.

use super::cursor::GgufError;
use super::file::Gguf;
use super::tensor::TensorInfo;
use super::value::{Value, ValueKind};
use alloc::vec::Vec;

impl Gguf {
    /// Whether the metadata holds `key`, of any type.
    pub fn has(&self, key: &[u8]) -> bool {
        self.get(key).is_some()
    }

    pub fn int(&self, key: &[u8]) -> Result<i128, GgufError> {
        match self.get(key) {
            Some(Value::Int(v)) => Ok(*v),
            _ => Err(GgufError::Missing),
        }
    }

    pub fn u32(&self, key: &[u8]) -> Result<u32, GgufError> {
        u32::try_from(self.int(key)?).map_err(|_| GgufError::Malformed)
    }

    pub fn bool(&self, key: &[u8]) -> Result<bool, GgufError> {
        match self.get(key) {
            Some(Value::Bool(b)) => Ok(*b),
            _ => Err(GgufError::Missing),
        }
    }

    pub fn f32(&self, key: &[u8]) -> Result<f32, GgufError> {
        match self.get(key) {
            Some(Value::Float(v)) => Ok(*v as f32),
            _ => Err(GgufError::Missing),
        }
    }

    pub fn str(&self, key: &[u8]) -> Result<&[u8], GgufError> {
        match self.get(key) {
            Some(Value::Str(r)) => Ok(&self.head[r.clone()]),
            _ => Err(GgufError::Missing),
        }
    }

    /// `key` under the architecture of the model: "qwen3.block_count" for
    /// `arch_key(b"block_count")` on a Qwen3 file.
    pub fn arch_key(&self, suffix: &[u8]) -> Result<Vec<u8>, GgufError> {
        let mut k = self.str(b"general.architecture")?.to_vec();
        k.push(b'.');
        k.extend_from_slice(suffix);
        Ok(k)
    }

    /// The strings of a string array, in order.
    pub fn strings(&self, key: &[u8]) -> Result<impl Iterator<Item = &[u8]>, GgufError> {
        let (len, bytes) = match self.get(key) {
            Some(Value::Array { kind: ValueKind::Str, len, bytes }) => (*len, bytes.clone()),
            _ => return Err(GgufError::Missing),
        };
        let mut rest = &self.head[bytes];
        Ok((0..len).map(move |_| {
            let mut n = [0u8; 8];
            n.copy_from_slice(&rest[..8]);
            let n = u64::from_le_bytes(n) as usize;
            let s = &rest[8..8 + n];
            rest = &rest[8 + n..];
            s
        }))
    }

    /// The elements of an i32 array.
    pub fn i32s(&self, key: &[u8]) -> Result<impl Iterator<Item = i32> + '_, GgufError> {
        match self.get(key) {
            Some(Value::Array { kind: ValueKind::I32, bytes, .. }) => Ok(self.head[bytes.clone()]
                .chunks_exact(4)
                .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))),
            _ => Err(GgufError::Missing),
        }
    }

    /// Every metadata entry key and value, in the order of the file.
    pub fn metadata(&self) -> impl Iterator<Item = (&[u8], &Value)> {
        self.meta.iter().map(|(k, v)| (&self.head[k.clone()], v))
    }

    /// The bytes of the header: where the tensor table ends.
    pub fn head_len(&self) -> usize {
        self.head.len()
    }

    pub fn tensor(&self, name: &[u8]) -> Option<&TensorInfo> {
        self.tensors.iter().find(|t| self.head.get(t.name.clone()) == Some(name))
    }

    pub fn tensor_name(&self, t: &TensorInfo) -> &[u8] {
        &self.head[t.name.clone()]
    }
}
