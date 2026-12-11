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
//! The bytes of the receipt, as abi/engine.toml [receipt_v1] lays them out.

use crate::receipt::RECEIPT_FORMAT;
use crate::{Body, CpuClass, EndState, KvBits, Mode, Reader, Receipt, WireError, Writer};

impl Receipt {
    /// The bytes of the sealed part, the ones the digest covers.
    pub(crate) fn sealed_bytes(&self) -> [u8; Receipt::SEALED] {
        let mut out = [0u8; Receipt::SEALED];
        let mut at = 0;
        let mut put = |b: &[u8]| {
            out[at..at + b.len()].copy_from_slice(b);
            at += b.len();
        };
        for v in [RECEIPT_FORMAT, self.mode as u32, self.cpu_class as u32, self.engine_version] {
            put(&v.to_le_bytes());
        }
        for d in [
            &self.model_sha256,
            &self.fitted_sha256,
            &self.adapter_sha256,
            &self.draft_sha256,
            &self.prefix,
            &self.input_sha256,
            &self.output_sha256,
        ] {
            put(d);
        }
        put(&self.seed.to_le_bytes());
        for v in [
            self.temperature_16,
            self.top_k,
            self.top_p_16,
            self.kv_bits as u32,
            self.n_input,
            self.n_output,
        ] {
            put(&v.to_le_bytes());
        }
        put(&self.start_position.to_le_bytes());
        put(&(self.end_state as u32).to_le_bytes());
        put(&self.draft_k.to_le_bytes());
        out
    }
}

impl Body for Receipt {
    const SIZE: usize = Receipt::SIZE;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.bytes(&self.sealed())
    }

    /// Reads a receipt and refuses one whose digest is not its bytes', or
    /// one for a request that had not finished.
    fn get(r: &mut Reader) -> Result<Self, WireError> {
        if r.u32()? != RECEIPT_FORMAT {
            return Err(WireError::BadVersion);
        }
        let mode = Mode::from_u32(r.u32()?)?;
        let cpu_class = CpuClass::from_u32(r.u32()?)?;
        let engine_version = r.u32()?;
        let mut d = [[0u8; 32]; 7];
        for slot in d.iter_mut() {
            *slot = r.digest()?;
        }
        let receipt = Receipt {
            mode,
            cpu_class,
            engine_version,
            model_sha256: d[0],
            fitted_sha256: d[1],
            adapter_sha256: d[2],
            draft_sha256: d[3],
            prefix: d[4],
            input_sha256: d[5],
            output_sha256: d[6],
            seed: r.u64()?,
            temperature_16: r.u32()?,
            top_k: r.u32()?,
            top_p_16: r.u32()?,
            kv_bits: KvBits::from_u32(r.u32()?)?,
            n_input: r.u32()?,
            n_output: r.u32()?,
            start_position: r.u64()?,
            end_state: EndState::from_u32(r.u32()?)?,
            draft_k: r.u32()?,
        };
        if receipt.end_state == EndState::Running || r.digest()? != receipt.digest() {
            return Err(WireError::BadValue);
        }
        Ok(receipt)
    }
}
