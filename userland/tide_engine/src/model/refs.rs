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
//! A tensor as the forward pass reads it: format, shape and file range.

use crate::gguf::{Gguf, GgufError};
use crate::quant::GgmlType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TensorRef {
    pub ty: GgmlType,
    pub row_len: usize,
    pub rows: usize,
    pub offset: u64,
    pub bytes: u64,
}

impl TensorRef {
    pub fn find(g: &Gguf, name: &[u8]) -> Result<TensorRef, GgufError> {
        let t = g.tensor(name).ok_or(GgufError::Missing)?;
        Ok(TensorRef {
            ty: t.ty,
            row_len: t.row_len(),
            rows: t.rows(),
            offset: t.offset,
            bytes: t.bytes,
        })
    }

    /// Checks the shape the forward pass expects: rows of `row_len`.
    pub fn shaped(self, row_len: usize, rows: usize) -> Result<TensorRef, GgufError> {
        if self.row_len == row_len && self.rows == rows {
            Ok(self)
        } else {
            Err(GgufError::Malformed)
        }
    }

    pub fn row_bytes(&self) -> usize {
        self.bytes as usize / self.rows
    }

    /// Rows `first..first + rows` alone, as a tensor of their own.
    pub fn row_range(&self, first: usize, rows: usize) -> TensorRef {
        let row = self.row_bytes() as u64;
        TensorRef {
            rows,
            offset: self.offset + first as u64 * row,
            bytes: rows as u64 * row,
            ..*self
        }
    }

    pub fn end(&self) -> u64 {
        self.offset + self.bytes
    }
}
