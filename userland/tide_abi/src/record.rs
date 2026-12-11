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
//! The head of an inference record: the evidence that the tokens of a request came
//! from its model, by re-execution. It carries the receipt of the request whole
//! (model, fitted model and adapter digests, seed, sampling, CPU class and
//! the output token stream digest), the kernel set the engine computed
//! with, and the digests of the prompt of the request and of the session
//! whole context before the output, whose tokens follow the head, then the
//! those of output. A machine of the CPU class of the receipt re-runs it to check it:
//! proof by re-execution, not a zero-knowledge proof of inference.

use crate::{token_digest, Body, Reader, Receipt, WireError, Writer};

pub const RECORD_FORMAT: u32 = 1;

/// The domain the digest of the record is taken under.
pub const RECORD_DOMAIN: &[u8] = b"NONOS.engine.inference.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordHead {
    /// The kernel set of the engine: which arithmetic its classes share.
    pub kernel_set: u32,
    /// Tokens of context before the output: `start_position + n_input`.
    pub n_context: u32,
    /// SHA-256 of the input of the request, the last `n_input` of the context.
    pub prompt_sha256: [u8; 32],
    pub receipt: Receipt,
}

impl RecordHead {
    /// The head of the record of a request, from its receipt and its context.
    pub fn new(receipt: Receipt, kernel_set: u32, context: &[u32]) -> RecordHead {
        let n_prompt = (receipt.n_input as usize).min(context.len());
        RecordHead {
            kernel_set,
            n_context: context.len() as u32,
            prompt_sha256: token_digest(context[context.len() - n_prompt..].iter().copied()),
            receipt,
        }
    }

    /// The digest of the record: BLAKE3 of the domain, then the bytes of the head,
    /// which bind its token streams through their digests.
    pub fn digest(&self) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(RECORD_DOMAIN);
        h.update(&self.bytes());
        *h.finalize().as_bytes()
    }

    /// The bytes of the head, as `put` writes them.
    pub fn bytes(&self) -> [u8; Self::SIZE] {
        let r = &self.receipt;
        let mut out = [0u8; Self::SIZE];
        let words = [RECORD_FORMAT, self.kernel_set, self.n_context, r.n_input, r.n_output, 0];
        for (i, v) in words.iter().enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
        }
        out[24..56].copy_from_slice(&self.prompt_sha256);
        out[56..88].copy_from_slice(&r.input_sha256);
        out[88..].copy_from_slice(&r.sealed());
        out
    }

    /// Whether `context` and `output` are the streams the head names.
    pub fn holds(&self, context: &[u32], output: &[u32]) -> bool {
        let r = &self.receipt;
        let prompt = context.len().checked_sub(r.n_input as usize).map(|at| &context[at..]);
        context.len() as u64 == self.n_context as u64
            && output.len() as u64 == r.n_output as u64
            && prompt.is_some_and(|p| token_digest(p.iter().copied()) == self.prompt_sha256)
            && token_digest(context.iter().copied()) == r.input_sha256
            && token_digest(output.iter().copied()) == r.output_sha256
    }
}

impl Body for RecordHead {
    const SIZE: usize = 88 + Receipt::SIZE;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.bytes(&self.bytes())
    }

    /// Reads a head and refuses one whose counts or context digest
    /// disagree with its receipt.
    fn get(r: &mut Reader) -> Result<Self, WireError> {
        if r.u32()? != RECORD_FORMAT {
            return Err(WireError::BadVersion);
        }
        let (kernel_set, n_context, n_prompt, n_output, reserved) =
            (r.u32()?, r.u32()?, r.u32()?, r.u32()?, r.u32()?);
        let (prompt_sha256, context_sha256) = (r.digest()?, r.digest()?);
        let receipt = Receipt::get(r)?;
        let context = receipt.start_position.checked_add(receipt.n_input as u64);
        if reserved != 0
            || n_prompt != receipt.n_input
            || n_output != receipt.n_output
            || context != Some(n_context as u64)
            || context_sha256 != receipt.input_sha256
        {
            return Err(WireError::BadValue);
        }
        Ok(RecordHead { kernel_set, n_context, prompt_sha256, receipt })
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_context, self.receipt.n_output]
    }
}
