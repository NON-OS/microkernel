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

//! Any bytes as a capsule ELF through the loader's RELATIVE relocation pass
//! (src/elf/loader/core/relocate.rs and rela_table.rs, as they ship), over
//! one data page mapped writable: the pass never panics, and every 8-byte
//! word of the page it changes holds the load base plus the addend of a
//! RELATIVE entry of the file that names that word's exact offset. The input is laid over a well-formed image with relocations, so the
//! fuzzer reaches the table and its entries as often as the header checks.

#![no_main]

use libfuzzer_sys::fuzz_target;

/// A small well-formed image: header, three program headers (a writable
/// PT_LOAD at 0x1000, PT_DYNAMIC, the table's PT_LOAD), the dynamic section
/// and two RELATIVE entries into the data page.
fn seed() -> Vec<u8> {
    let mut out = vec![0u8; 64 + 3 * 56 + 48 + 48];
    let put = |o: &mut Vec<u8>, at: usize, b: &[u8]| o[at..at + b.len()].copy_from_slice(b);
    put(&mut out, 0, &[0x7f, b'E', b'L', b'F', 2, 1, 1, 0]);
    put(&mut out, 16, &3u16.to_le_bytes());
    put(&mut out, 18, &62u16.to_le_bytes());
    put(&mut out, 20, &1u32.to_le_bytes());
    put(&mut out, 32, &64u64.to_le_bytes());
    put(&mut out, 52, &64u16.to_le_bytes());
    put(&mut out, 54, &56u16.to_le_bytes());
    put(&mut out, 56, &3u16.to_le_bytes());
    let dyn_off = 64 + 3 * 56;
    let rela_off = dyn_off + 48;
    let ph = |o: &mut Vec<u8>, i: usize, ty: u32, fl: u32, off: u64, va: u64, sz: u64| {
        let at = 64 + i * 56;
        put(o, at, &ty.to_le_bytes());
        put(o, at + 4, &fl.to_le_bytes());
        put(o, at + 8, &off.to_le_bytes());
        put(o, at + 16, &va.to_le_bytes());
        put(o, at + 24, &va.to_le_bytes());
        put(o, at + 32, &sz.to_le_bytes());
        put(o, at + 40, &sz.max(0x2000).to_le_bytes());
        put(o, at + 48, &1u64.to_le_bytes());
    };
    ph(&mut out, 0, 1, 6, 0, 0x1000, 0);
    ph(&mut out, 1, 2, 4, dyn_off as u64, 0x9000, 48);
    ph(&mut out, 2, 1, 4, rela_off as u64, 0x8000, 48);
    for (i, w) in [7u64, 0x8000, 8, 48, 0, 0].iter().enumerate() {
        put(&mut out, dyn_off + 8 * i, &w.to_le_bytes());
    }
    for (i, w) in [0x1010u64, 8, 0x40, 0x1ff8, 8, 0x80].iter().enumerate() {
        put(&mut out, rela_off + 8 * i, &w.to_le_bytes());
    }
    out
}

fuzz_target!(|data: &[u8]| {
    // The first byte picks raw bytes or edits of the seed: (offset, byte) pairs.
    let bytes = match data.split_first() {
        Some((&b, rest)) if b & 1 == 0 => {
            let mut img = seed();
            for pair in rest.chunks_exact(3) {
                let at = usize::from(u16::from_le_bytes([pair[0], pair[1]])) % (img.len() + 8);
                if at >= img.len() {
                    img.push(pair[2]);
                } else {
                    img[at] = pair[2];
                }
            }
            img
        }
        _ => data.to_vec(),
    };
    let Some((_, page, named)) = elf_loader_proofs::relocate_any(&bytes) else { return };
    for (word, chunk) in page.chunks_exact(8).enumerate() {
        let value = u64::from_le_bytes(chunk.try_into().unwrap());
        if value != 0 {
            let at = word * 8;
            assert!(
                named.contains(&(at, value)),
                "the word at {at:#x} holds {value:#x}, which no RELATIVE entry names"
            );
        }
    }
    assert!(page.len() == 4096);
});
