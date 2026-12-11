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
//! The reply to status: the counters the Tide gates are measured with.

use crate::{Body, Reader, WireError, Writer};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub waves: u64,
    pub tokens: u64,
    pub drafted_accepted: u64,
    pub bytes_streamed: u64,
    pub sessions_alive: u32,
    pub sessions_active: u32,
    pub sessions_asleep: u32,
    pub models_open: u32,
    pub resident_bytes: u64,
    pub kv_bytes: u64,
}

impl Body for Status {
    const SIZE: usize = 64;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.waves)?;
        w.u64(self.tokens)?;
        w.u64(self.drafted_accepted)?;
        w.u64(self.bytes_streamed)?;
        w.u32(self.sessions_alive)?;
        w.u32(self.sessions_active)?;
        w.u32(self.sessions_asleep)?;
        w.u32(self.models_open)?;
        w.u64(self.resident_bytes)?;
        w.u64(self.kv_bytes)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        Ok(Status {
            waves: r.u64()?,
            tokens: r.u64()?,
            drafted_accepted: r.u64()?,
            bytes_streamed: r.u64()?,
            sessions_alive: r.u32()?,
            sessions_active: r.u32()?,
            sessions_asleep: r.u32()?,
            models_open: r.u32()?,
            resident_bytes: r.u64()?,
            kv_bytes: r.u64()?,
        })
    }
}
