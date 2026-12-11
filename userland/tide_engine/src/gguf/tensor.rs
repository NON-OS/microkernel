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
//! The entry of a tensor in the header: its name, shape, format and where its
//! bytes lie in the file.

use super::cursor::{Cursor, GgufError};
use crate::quant::GgmlType;
use core::ops::Range;

const MAX_DIMS: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TensorInfo {
    pub name: Range<usize>,
    /// Innermost first, as GGUF orders them: dims[0] is the length of a row.
    pub dims: [u64; MAX_DIMS],
    pub ty: GgmlType,
    /// From the start of the file, once the data section is placed.
    pub offset: u64,
    pub bytes: u64,
}

impl TensorInfo {
    pub fn read(c: &mut Cursor) -> Result<TensorInfo, GgufError> {
        let name = c.string()?;
        let n_dims = c.u32()? as usize;
        if n_dims == 0 || n_dims > MAX_DIMS {
            return Err(GgufError::Malformed);
        }
        let mut dims = [1u64; MAX_DIMS];
        for d in dims.iter_mut().take(n_dims) {
            *d = c.u64()?;
        }
        if dims.contains(&0) {
            return Err(GgufError::Malformed);
        }
        let raw = c.u32()?;
        let ty = GgmlType::from_u32(raw).ok_or(GgufError::UnknownTensorType(raw))?;
        let offset = c.u64()?;
        let rows = dims[1..].iter().try_fold(1u64, |a, d| a.checked_mul(*d));
        let row_bytes = ty.row_bytes(dims[0]);
        let bytes = match (rows, row_bytes) {
            (Some(r), Some(b)) => r.checked_mul(b).ok_or(GgufError::Malformed)?,
            _ => return Err(GgufError::Malformed),
        };
        Ok(TensorInfo { name, dims, ty, offset, bytes })
    }

    pub fn row_len(&self) -> usize {
        self.dims[0] as usize
    }

    /// Rows: every dimension but the first, multiplied out.
    pub fn rows(&self) -> usize {
        (self.dims[1] * self.dims[2] * self.dims[3]) as usize
    }
}
