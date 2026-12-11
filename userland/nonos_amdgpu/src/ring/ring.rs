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

//! A ring of a power-of-two number of dwords, written by the driver at
//! `wptr` and read by the CP at `rptr`, both dword indices into it. One
//! slot always stays empty, so equal pointers mean empty, never full.

use super::error::{Pm4Error, RingError};
use super::pm4::{encode, Header, BODY_MAX};

/// The smallest ring: a header, one body dword and the empty slot, rounded
/// up to a power of two.
pub const RING_MIN: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ring {
    size: u32,
    wptr: u32,
    rptr: u32,
}

impl Ring {
    pub fn new(size: u32) -> Result<Ring, RingError> {
        if !size.is_power_of_two() {
            return Err(RingError::NotPowerOfTwo { size });
        }
        if size < RING_MIN {
            return Err(RingError::TooSmall { size });
        }
        Ok(Ring { size, wptr: 0, rptr: 0 })
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn wptr(&self) -> u32 {
        self.wptr
    }

    pub fn rptr(&self) -> u32 {
        self.rptr
    }

    /// Dwords written and not yet read.
    pub fn used(&self) -> u32 {
        self.wptr.wrapping_sub(self.rptr) & (self.size - 1)
    }

    /// Dwords that can be written now.
    pub fn free(&self) -> u32 {
        self.size - 1 - self.used()
    }

    /// Writes `parts` in order at `wptr`, wrapping at the end of the ring, and
    /// returns the new `wptr` for the doorbell. All or nothing.
    pub fn write(&mut self, buf: &mut [u32], parts: &[&[u32]]) -> Result<u32, RingError> {
        if buf.len() != self.size as usize {
            return Err(RingError::BufferSize { have: buf.len(), want: self.size });
        }
        let need: usize = parts.iter().map(|p| p.len()).sum();
        if need == 0 {
            return Err(RingError::Empty);
        }
        if need > self.free() as usize {
            return Err(RingError::Full { need, free: self.free() });
        }
        let mut at = self.wptr as usize;
        for word in parts.iter().flat_map(|p| p.iter()) {
            buf[at] = *word;
            at = (at + 1) & (self.size as usize - 1);
        }
        self.wptr = at as u32;
        Ok(self.wptr)
    }

    /// Writes one type-3 packet: `h` describes it, `body` is its payload.
    pub fn packet(&mut self, buf: &mut [u32], h: Header, body: &[u32]) -> Result<u32, RingError> {
        if body.len() > BODY_MAX {
            return Err(RingError::Packet(Pm4Error::BodyTooLong { len: body.len() }));
        }
        let header = encode(Header { body: body.len() as u32, ..h }).map_err(RingError::Packet)?;
        self.write(buf, &[&[header], body])
    }

    /// Takes the read pointer of the CP, freeing what it has read. Returns how
    /// many dwords that freed.
    pub fn retire(&mut self, rptr: u32) -> Result<u32, RingError> {
        if rptr >= self.size {
            return Err(RingError::RptrOutOfRange { rptr });
        }
        let advance = rptr.wrapping_sub(self.rptr) & (self.size - 1);
        if advance > self.used() {
            return Err(RingError::RptrPastWptr { rptr, wptr: self.wptr });
        }
        self.rptr = rptr;
        Ok(advance)
    }
}
