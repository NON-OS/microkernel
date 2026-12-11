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
//! Metadata values. Scalars are decoded; strings and arrays stay ranges of
//! the header, since the arrays of a tokenizer hold hundreds of thousands of
//! entries the engine reads only when it needs them.

use super::cursor::{Cursor, GgufError};
use core::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    F32,
    Bool,
    Str,
    Array,
    U64,
    I64,
    F64,
}

impl ValueKind {
    fn from_u32(v: u32) -> Result<ValueKind, GgufError> {
        use ValueKind::*;
        const ORDER: [ValueKind; 13] =
            [U8, I8, U16, I16, U32, I32, F32, Bool, Str, Array, U64, I64, F64];
        ORDER.get(v as usize).copied().ok_or(GgufError::UnknownValueType(v))
    }

    /// Bytes of one scalar of this kind; None for strings and arrays.
    fn width(self) -> Option<u64> {
        use ValueKind::*;
        match self {
            U8 | I8 | Bool => Some(1),
            U16 | I16 => Some(2),
            U32 | I32 | F32 => Some(4),
            U64 | I64 | F64 => Some(8),
            Str | Array => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Every integer kind, widened; `as_u32` and friends narrow it back.
    Int(i128),
    Float(f64),
    Bool(bool),
    Str(Range<usize>),
    /// An array element kind, length, and the bytes its elements span.
    Array {
        kind: ValueKind,
        len: u64,
        bytes: Range<usize>,
    },
}

impl Value {
    pub fn read(c: &mut Cursor, kind: ValueKind) -> Result<Value, GgufError> {
        Ok(match kind {
            ValueKind::U8 => Value::Int(c.take(1).map(|r| c.bytes[r.start])? as i128),
            ValueKind::I8 => Value::Int(c.take(1).map(|r| c.bytes[r.start] as i8)? as i128),
            ValueKind::U16 => Value::Int(u16::from_le_bytes(two(c)?) as i128),
            ValueKind::I16 => Value::Int(i16::from_le_bytes(two(c)?) as i128),
            ValueKind::U32 => Value::Int(c.u32()? as i128),
            ValueKind::I32 => Value::Int(c.u32()? as i32 as i128),
            ValueKind::F32 => Value::Float(f32::from_bits(c.u32()?) as f64),
            ValueKind::Bool => Value::Bool(c.take(1).map(|r| c.bytes[r.start] != 0)?),
            ValueKind::Str => Value::Str(c.string()?),
            ValueKind::U64 => Value::Int(c.u64()? as i128),
            ValueKind::I64 => Value::Int(c.u64()? as i64 as i128),
            ValueKind::F64 => Value::Float(f64::from_bits(c.u64()?)),
            ValueKind::Array => {
                let kind = ValueKind::from_u32(c.u32()?)?;
                let len = c.u64()?;
                let start = c.at;
                match kind.width() {
                    Some(w) => {
                        c.take(len.checked_mul(w).ok_or(GgufError::Malformed)?)?;
                    }
                    None if kind == ValueKind::Str => {
                        (0..len).try_for_each(|_| c.string().map(drop))?
                    }
                    None => return Err(GgufError::Malformed),
                }
                Value::Array { kind, len, bytes: start..c.at }
            }
        })
    }

    pub fn read_kind(c: &mut Cursor) -> Result<ValueKind, GgufError> {
        ValueKind::from_u32(c.u32()?)
    }
}

fn two(c: &mut Cursor) -> Result<[u8; 2], GgufError> {
    let r = c.take(2)?;
    Ok([c.bytes[r.start], c.bytes[r.start + 1]])
}
