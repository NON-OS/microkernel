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

//! The tags of RFC 10049 section 5: four ASCII bytes read as
//! a little-endian uint32, the order messages sort them in.

const fn tag(b: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*b)
}

pub const VER: u32 = tag(b"VER\0");
pub const SRV: u32 = tag(b"SRV\0");
pub const SIG: u32 = tag(b"SIG\0");
pub const NONC: u32 = tag(b"NONC");
pub const TYPE: u32 = tag(b"TYPE");
pub const PATH: u32 = tag(b"PATH");
pub const SREP: u32 = tag(b"SREP");
pub const CERT: u32 = tag(b"CERT");
pub const INDX: u32 = tag(b"INDX");
pub const RADI: u32 = tag(b"RADI");
pub const MIDP: u32 = tag(b"MIDP");
pub const VERS: u32 = tag(b"VERS");
pub const ROOT: u32 = tag(b"ROOT");
pub const DELE: u32 = tag(b"DELE");
pub const PUBK: u32 = tag(b"PUBK");
pub const MINT: u32 = tag(b"MINT");
pub const MAXT: u32 = tag(b"MAXT");
pub const ZZZZ: u32 = tag(b"ZZZZ");
