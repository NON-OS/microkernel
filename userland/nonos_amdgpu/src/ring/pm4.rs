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

//! The PM4 type-3 header. Bits 31:30 the packet type (3), 29:16 the body
//! length less one, 15:8 the opcode, 7:2 reserved, 1 the shader type
//! (compute), 0 predication. Linux amdgpu: PACKET3, PACKET3_COMPUTE and the
//! CP_PACKET_GET_* macros in nvd.h; Mesa: PKT3, PKT3_SHADER_TYPE_S and
//! PKT3_PREDICATE in src/amd/common/sid.h.

use super::error::Pm4Error;

/// The most body dwords one packet carries: the count field is 14 bits.
pub const BODY_MAX: usize = 0x4000;

const TYPE3: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub opcode: u8,
    /// Body dwords after the header, 1 to BODY_MAX.
    pub body: u32,
    pub compute: bool,
    pub predicate: bool,
}

/// The header word for `h`.
pub fn encode(h: Header) -> Result<u32, Pm4Error> {
    if h.body == 0 {
        return Err(Pm4Error::BodyEmpty);
    }
    if h.body as usize > BODY_MAX {
        return Err(Pm4Error::BodyTooLong { len: h.body as usize });
    }
    Ok(TYPE3 << 30
        | (h.body - 1) << 16
        | (h.opcode as u32) << 8
        | (h.compute as u32) << 1
        | h.predicate as u32)
}

/// The header `word` holds, if it is a well-formed type-3 header.
pub fn decode(word: u32) -> Result<Header, Pm4Error> {
    let packet_type = (word >> 30) as u8;
    if packet_type as u32 != TYPE3 {
        return Err(Pm4Error::NotType3 { packet_type });
    }
    let bits = ((word >> 2) & 0x3F) as u8;
    if bits != 0 {
        return Err(Pm4Error::Reserved { bits });
    }
    Ok(Header {
        opcode: (word >> 8) as u8,
        body: ((word >> 16) & 0x3FFF) + 1,
        compute: word & 2 != 0,
        predicate: word & 1 != 0,
    })
}
