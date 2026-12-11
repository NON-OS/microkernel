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
//! Where the bytes of a tensor are when the forward pass reads them: the whole
//! file in memory, or the one layer a wave has brought in.

use super::TensorRef;
use alloc::vec::Vec;

pub trait Store: Sync {
    /// The bytes of the tensor. The forward pass asks only for tensors the store
    /// holds; asking for another is a caller bug and panics.
    fn bytes(&self, t: &TensorRef) -> &[u8];

    /// An f32 vector tensor, the norms' weights and biases, widened.
    fn f32s(&self, t: &TensorRef) -> Vec<f32> {
        let mut out = alloc::vec![0f32; t.row_len * t.rows];
        crate::quant::dequantize_row(t.ty, self.bytes(t), &mut out);
        out
    }
}

/// A whole model file in memory.
pub struct Resident<'a> {
    pub file: &'a [u8],
}

impl Store for Resident<'_> {
    fn bytes(&self, t: &TensorRef) -> &[u8] {
        &self.file[t.offset as usize..t.end() as usize]
    }
}
