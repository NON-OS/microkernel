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

//! Framing for the Intel target, so its checks past the first bytes are
//! reached: a Read Version answer built TLV by TLV from the kinds the
//! driver reads, and an .sfi file whose RSA and ECDSA headers carry the
//! versions the layout looks for.

/// The TLV kinds `tlv::parse` keeps, and one it passes over.
const KINDS: [u8; 10] = [0x10, 0x11, 0x12, 0x1c, 0x1d, 0x1f, 0x2d, 0x2f, 0x50, 0x30];

/// TLVs from `b`: a kind chosen from `KINDS`, a length under 12, and that
/// many octets, while `b` lasts.
pub fn answer(mut b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let [k, n, rest @ ..] = b {
        let len = usize::from(*n % 12).min(rest.len());
        out.extend([KINDS[usize::from(*k % 10)], len as u8]);
        out.extend_from_slice(&rest[..len]);
        b = &rest[len..];
    }
    out
}

/// `fw` with the RSA header's version, and when `ecdsa`, the ECDSA one's,
/// written where the layout reads them, once the file is long enough.
pub fn sfi(fw: &[u8], ecdsa: bool) -> Vec<u8> {
    let mut f = fw.to_vec();
    if f.len() >= 12 {
        f[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
    }
    if ecdsa && f.len() >= 644 + 12 {
        f[644] = 0x06;
        f[652..656].copy_from_slice(&0x0002_0000u32.to_le_bytes());
    }
    f
}
