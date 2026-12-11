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

//! A multi-touch firmware file (`HIDF`), as the Asahi installer writes it
//! from macOS images and Asahi Linux checks it before sending it to the
//! trackpad (AsahiLinux/linux at 201be96, dockchannel-hid.c,
//! dchid_get_firmware): five le32 words, magic "HIDF" (0x46444948),
//! version 1, the header length, the length of the payload, and the offset in
//! the payload of the byte that names the interface. The file is checked
//! against the manifest first (firmware_manifest.rs); this checks its form.
//! Linux reads the header before knowing the file holds one; here a file
//! shorter than its header is refused.

pub const MAGIC: u32 = 0x4644_4948;
pub const VERSION: u32 = 1;
const HDR: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HidfError {
    Short,
    Magic(u32),
    Version(u32),
    /// A header or payload past the file, or an interface byte past the
    /// payload.
    Bounds,
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The payload to send to interface `iface`, its interface byte set to it
/// when the offset is not 0, as Linux sets it.
pub fn payload(file: &[u8], iface: u8, out: &mut [u8]) -> Result<usize, HidfError> {
    let h = file.get(..HDR).ok_or(HidfError::Short)?;
    let (magic, version) = (le32(h, 0), le32(h, 4));
    if magic != MAGIC {
        return Err(HidfError::Magic(magic));
    }
    if version != VERSION {
        return Err(HidfError::Version(version));
    }
    let (hdr_len, len, at) = (le32(h, 8) as usize, le32(h, 12) as usize, le32(h, 16) as usize);
    if hdr_len < HDR || at >= len {
        return Err(HidfError::Bounds);
    }
    let data = file
        .get(hdr_len..hdr_len.checked_add(len).ok_or(HidfError::Bounds)?)
        .ok_or(HidfError::Bounds)?;
    let out = out.get_mut(..len).ok_or(HidfError::Bounds)?;
    out.copy_from_slice(data);
    if at != 0 {
        out[at] = iface;
    }
    Ok(len)
}
