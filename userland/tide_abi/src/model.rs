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
//! open_model and its reply.

use crate::{Body, CpuClass, Reader, WireError, Writer};

/// open_model flag: a fitted model that passed its sealed tests may serve.
pub const ALLOW_FITTED: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenModel {
    pub model_sha256: [u8; 32],
    /// All zero for none.
    pub fitted_sha256: [u8; 32],
    /// All zero for none.
    pub adapter_sha256: [u8; 32],
    pub flags: u32,
}

impl Body for OpenModel {
    const SIZE: usize = 104;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.digest(&self.model_sha256)?;
        w.digest(&self.fitted_sha256)?;
        w.digest(&self.adapter_sha256)?;
        w.u32(self.flags)?;
        w.u32(0)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let model_sha256 = r.digest()?;
        let fitted_sha256 = r.digest()?;
        let adapter_sha256 = r.digest()?;
        let flags = r.u32()?;
        if flags & !ALLOW_FITTED != 0 || r.u32()? != 0 || model_sha256 == [0; 32] {
            return Err(WireError::BadValue);
        }
        Ok(OpenModel { model_sha256, fitted_sha256, adapter_sha256, flags })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    pub handle: u32,
    pub n_layers: u32,
    pub n_vocab: u32,
    pub n_ctx_max: u32,
    pub n_experts: u32,
    pub n_experts_used: u32,
    pub layer_bytes_max: u64,
    pub resident_bytes: u64,
    /// The model rides the tide from the SSD rather than staying in memory.
    pub streamed: bool,
    pub cpu_class: CpuClass,
}

impl Body for ModelInfo {
    const SIZE: usize = 48;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.handle)?;
        w.u32(self.n_layers)?;
        w.u32(self.n_vocab)?;
        w.u32(self.n_ctx_max)?;
        w.u32(self.n_experts)?;
        w.u32(self.n_experts_used)?;
        w.u64(self.layer_bytes_max)?;
        w.u64(self.resident_bytes)?;
        w.u32(self.streamed as u32)?;
        w.u32(self.cpu_class as u32)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let info = ModelInfo {
            handle: r.u32()?,
            n_layers: r.u32()?,
            n_vocab: r.u32()?,
            n_ctx_max: r.u32()?,
            n_experts: r.u32()?,
            n_experts_used: r.u32()?,
            layer_bytes_max: r.u64()?,
            resident_bytes: r.u64()?,
            streamed: match r.u32()? {
                0 => false,
                1 => true,
                _ => return Err(WireError::BadValue),
            },
            cpu_class: CpuClass::from_u32(r.u32()?)?,
        };
        if info.handle == 0 || info.n_experts_used > info.n_experts {
            return Err(WireError::BadValue);
        }
        Ok(info)
    }
}
