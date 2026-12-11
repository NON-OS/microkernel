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
//! The RTKit buffers of the SMC, which lie in its own SRAM: each request comes
//! with the address the SMC chose, and is answered with that address, as
//! m1n1 and Linux macsmc.c answer it. A request without one asks for
//! RAM, which the SMC is never given. The kernel neither maps nor touches
//! these buffers; it keeps the addresses, up to `KEPT`, for the log that
//! says where the SRAM of the SMC lies. Pure.

use super::rtkit_session::Buffers;

pub const KEPT: usize = 4;

/// One buffer the SMC named: its endpoint, length and address.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub endpoint: u8,
    pub bytes: u64,
    pub at: u64,
}

#[derive(Debug, Default)]
pub struct SramBuffers {
    pub named: [Named; KEPT],
    pub count: usize,
}

impl Buffers for SramBuffers {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        let at = at?;
        if let Some(slot) = self.named.get_mut(self.count) {
            *slot = Named { endpoint, bytes, at };
            self.count += 1;
        }
        Some(at)
    }
}
