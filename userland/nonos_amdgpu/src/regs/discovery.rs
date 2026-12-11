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

//! The IP discovery binary the IFWI leaves at the top of VRAM. Layout and
//! constants: drivers/gpu/drm/amd/include/discovery.h (struct
//! binary_header); the checksum rule: amdgpu_discovery_verify_binary and
//! amdgpu_discovery_calculate_checksum in amdgpu_discovery.c.

/// The binary sits this far below the end of VRAM (DISCOVERY_TMR_OFFSET).
pub const TMR_OFFSET: u64 = 64 << 10;

/// The first word of the binary header, bytes 07 14 21 28 (BINARY_SIGNATURE).
pub const BINARY_SIGNATURE: u32 = 0x2821_1407;

/// The signature of the IP discovery table, "IPDS" (DISCOVERY_TABLE_SIGNATURE).
pub const IP_DISCOVERY_SIGNATURE: u32 = 0x5344_5049;

/// The header up to and including binary_size; the checksum covers every
/// byte after binary_checksum, that is from byte 10 to binary_size.
const FIXED: usize = 12;
const SUMMED_FROM: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinaryHeader {
    pub version_major: u16,
    pub version_minor: u16,
    pub size: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveryRefusal {
    /// RCC_CONFIG_MEMSIZE read all ones: the function is not answering.
    DeviceGone,
    /// RCC_CONFIG_MEMSIZE read zero: no VRAM to hold a binary.
    NoVram,
    Short { have: usize },
    Signature { found: u32 },
    SizeTooSmall { size: u16 },
    SizeBeyond { size: u16, have: usize },
    Checksum { want: u16, got: u16 },
}

/// Where in VRAM the binary starts, from the value of RCC_CONFIG_MEMSIZE.
pub fn table_offset(memsize_mib: u32) -> Result<u64, DiscoveryRefusal> {
    match memsize_mib {
        u32::MAX => Err(DiscoveryRefusal::DeviceGone),
        0 => Err(DiscoveryRefusal::NoVram),
        mib => Ok(((mib as u64) << 20) - TMR_OFFSET),
    }
}

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

/// The header of the binary, once its signature, size and checksum hold.
pub fn binary_header(bytes: &[u8]) -> Result<BinaryHeader, DiscoveryRefusal> {
    if bytes.len() < FIXED {
        return Err(DiscoveryRefusal::Short { have: bytes.len() });
    }
    let found = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if found != BINARY_SIGNATURE {
        return Err(DiscoveryRefusal::Signature { found });
    }
    let size = le16(bytes, 10);
    if (size as usize) < FIXED {
        return Err(DiscoveryRefusal::SizeTooSmall { size });
    }
    if size as usize > bytes.len() {
        return Err(DiscoveryRefusal::SizeBeyond { size, have: bytes.len() });
    }
    let want = le16(bytes, 8);
    let got = bytes[SUMMED_FROM..size as usize].iter().fold(0u16, |s, b| s.wrapping_add(*b as u16));
    if got != want {
        return Err(DiscoveryRefusal::Checksum { want, got });
    }
    Ok(BinaryHeader { version_major: le16(bytes, 4), version_minor: le16(bytes, 6), size })
}
