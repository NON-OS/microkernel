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

//! The kernel reads a signed kernel file exactly as the loader does: for
//! the input as a file, and for a body of the input's length under a
//! footer whose flags, algorithms and region fields the input chooses
//! (magic, version and total held right, so the region rules are reached),
//! the kernel's reader takes the same kernel and proof bytes as the
//! loader's `parse_image_footer`, or refuses where the loader refuses.

#![no_main]

use boot_slots_proofs::image_format::parse_image_footer;
use boot_slots_proofs::kernel_footer::regions;
use libfuzzer_sys::fuzz_target;

fn loader(f: &[u8]) -> Option<(&[u8], &[u8])> {
    let p = parse_image_footer(f).ok()?;
    Some((p.kernel_bytes, p.proof_bytes?))
}

/// A body of `body` bytes, then a footer from `fields`: flags, hash and
/// signature algorithms, and the six region words, in that order.
fn framed(body: usize, fields: &[u8]) -> Vec<u8> {
    let mut f: Vec<u8> = (0..body).map(|i| i as u8).collect();
    let mut foot = [0u8; 64];
    foot[..8].copy_from_slice(b"NONOSIMG");
    foot[8..10].copy_from_slice(&1u16.to_le_bytes());
    let n = fields.len().min(4);
    foot[10..10 + n].copy_from_slice(&fields[..n]);
    foot[16..24].copy_from_slice(&((body + 64) as u64).to_le_bytes());
    for (i, w) in fields.get(4..).unwrap_or(&[]).chunks(2).take(6).enumerate() {
        let v = u16::from_le_bytes([w[0], *w.get(1).unwrap_or(&0)]) as u32 % (body as u32 + 65);
        foot[24 + 4 * i..28 + 4 * i].copy_from_slice(&v.to_le_bytes());
    }
    f.extend_from_slice(&foot);
    f
}

fuzz_target!(|data: &[u8]| {
    assert_eq!(regions(data), loader(data), "the input as a file");
    let (len, fields) = data.split_at(data.len().min(2));
    let body = len.iter().fold(0usize, |a, &b| a << 8 | b as usize) % 4096;
    let f = framed(body, fields);
    assert_eq!(regions(&f), loader(&f), "footer {:02x?}", &f[f.len() - 64..]);
});
