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
//! The head of an inference record: the request receipt and the lengths of
//! the token streams that follow it, the context of the session before the
//! output and the output itself. A machine of the class of the receipt re-runs
//! a record to check it; its digest is that of the receipt.

use crate::{token_digest, Body, Reader, Receipt, WireError, Writer};

pub const RECORD_FORMAT: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordHead {
    pub n_context: u32,
    pub receipt: Receipt,
}

impl RecordHead {
    pub fn digest(&self) -> [u8; 32] {
        self.receipt.digest()
    }

    /// Whether `context` and `output` are the streams the receipt names.
    pub fn holds(&self, context: &[u32], output: &[u32]) -> bool {
        context.len() as u64 == self.n_context as u64
            && output.len() as u64 == self.receipt.n_output as u64
            && token_digest(context.iter().copied()) == self.receipt.input_sha256
            && token_digest(output.iter().copied()) == self.receipt.output_sha256
    }
}

impl Body for RecordHead {
    const SIZE: usize = 16 + Receipt::SIZE;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        for v in [RECORD_FORMAT, self.n_context, self.receipt.n_output, 0] {
            w.u32(v)?;
        }
        self.receipt.put(w)
    }

    /// Reads a head and refuses one whose counts disagree with its receipt.
    fn get(r: &mut Reader) -> Result<Self, WireError> {
        if r.u32()? != RECORD_FORMAT {
            return Err(WireError::BadVersion);
        }
        let (n_context, n_output, reserved) = (r.u32()?, r.u32()?, r.u32()?);
        let receipt = Receipt::get(r)?;
        let context = receipt.start_position.checked_add(receipt.n_input as u64);
        if reserved != 0 || n_output != receipt.n_output || context != Some(n_context as u64) {
            return Err(WireError::BadValue);
        }
        Ok(RecordHead { n_context, receipt })
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_context, self.receipt.n_output]
    }
}
