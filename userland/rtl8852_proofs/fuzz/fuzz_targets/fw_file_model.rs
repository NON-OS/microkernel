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

//! A firmware file built from fuzz bytes, so the checks past the first
//! bytes are reached: suits whose header, sections and signatures agree
//! with their length, alone or in a multi-firmware container of up to
//! three, and now and then one octet changed after.

use rtl8852_proofs::fw::header::MAX_SECTIONS;
use rtl8852_proofs::fw::mfw::{MFW_SIG, TYPE_NORMAL, TYPE_NORMAL_CE};

/// A suit as `header::parse` reads one, drawn from `b`.
pub fn suit(b: &[u8; 16]) -> Vec<u8> {
    let count = usize::from(b[0]) % MAX_SECTIONS + 1;
    let dynamic = b[1] & 1 != 0;
    let base = 32 + 16 * count;
    let hdr_len = base + if dynamic { 4 + usize::from(b[1] >> 1 & 7) * 4 } else { 0 };
    let mut h = vec![0u8; hdr_len];
    let put =
        |h: &mut Vec<u8>, w: usize, v: u32| h[4 * w..4 * w + 4].copy_from_slice(&v.to_le_bytes());
    put(&mut h, 1, u32::from_le_bytes([b[2], b[3], b[4], b[5]]));
    put(&mut h, 3, (hdr_len as u32 & 0xff) << 16);
    put(&mut h, 6, (count as u32) << 8);
    put(&mut h, 7, u32::from(dynamic) << 16);
    if dynamic {
        put(&mut h, base / 4, (hdr_len - base) as u32);
    }
    let (mut body, mut sigs) = (0usize, 0usize);
    for i in 0..count {
        let x = b[6 + i % 10];
        let len = usize::from(x % 48) + 1;
        let sum = x & 0x40 != 0;
        let secure = x & 0x80 != 0 && i == 0;
        let s1 = len as u32 | u32::from(sum) << 28 | if secure { 9 << 24 } else { 0 };
        put(&mut h, 8 + i * 4, 0x0010_0000 + 0x1000 * i as u32);
        put(&mut h, 9 + i * 4, s1);
        put(&mut h, 10 + i * 4, u32::from(secure));
        body += len + if sum { 8 } else { 0 };
        sigs += if secure { 512 } else { 0 };
    }
    h.extend((0..body + sigs).map(|i| i as u8));
    h
}

/// Up to three suits in a container, entry `i` of cut `cuts[i]` and of the
/// normal, CE or another type by its low bits.
pub fn container(suits: &[Vec<u8>], cuts: &[u8]) -> Vec<u8> {
    let mut f = vec![0u8; 16 + 16 * suits.len()];
    (f[0], f[1]) = (MFW_SIG, suits.len() as u8);
    for (i, s) in suits.iter().enumerate() {
        let kind = [TYPE_NORMAL, TYPE_NORMAL_CE, 7][usize::from(cuts[i] % 3)];
        let e = 16 + 16 * i;
        (f[e], f[e + 1], f[e + 2]) = (cuts[i] >> 2 & 7, kind, (cuts[i] >> 5 & 1));
        let at = f.len() as u32;
        f[e + 4..e + 8].copy_from_slice(&at.to_le_bytes());
        f[e + 8..e + 12].copy_from_slice(&(s.len() as u32).to_le_bytes());
        f.extend_from_slice(s);
    }
    f
}
