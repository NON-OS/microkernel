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
    /// Writes the sealed part; the slice of the caller is exactly SEALED bytes.
    pub(crate) fn fill(&self, out: &mut [u8]) {
        let mut w = Writer::new(out);
        self.put_sealed(&mut w).expect("a receipt's sealed bytes fill exactly Receipt::SEALED");
    }

    fn put_sealed(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(RECEIPT_FORMAT)?;
        w.u32(self.mode as u32)?;
        w.u32(self.cpu_class as u32)?;
        w.u32(self.engine_version)?;
        [
            &self.model_sha256,
            &self.fitted_sha256,
            &self.adapter_sha256,
            &self.draft_sha256,
            &self.prefix,
            &self.input_sha256,
            &self.output_sha256,
        ]
        .into_iter()
        .try_for_each(|d| w.digest(d))?;
        w.u64(self.seed)?;
        w.u32(self.temperature_16)?;
        w.u32(self.top_k)?;
        w.u32(self.top_p_16)?;
        w.u32(self.kv_bits as u32)?;
        w.u32(self.n_input)?;
        w.u32(self.n_output)?;
        w.u64(self.start_position)?;
        w.u32(self.end_state as u32)?;
        w.u32(self.draft_k)
    }
}

impl Body for Receipt {
    const SIZE: usize = Receipt::SIZE;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        self.put_sealed(w)?;
        w.digest(&self.digest())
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
