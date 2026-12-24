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
//! A lossless WebP whose meta image names Huffman group 65535 is refused,
//! not the end of the process, when the heap cannot hold that many groups:
//! the groups take their room as the stream gives them, not all at once
//! for the count the meta image claims. This binary's allocator refuses any
//! one block past 24 MiB, as a capsule heap would, to show it.

use std::alloc::{GlobalAlloc, Layout, System};

use capsule_browser_proofs::browser::image::decode::{decode_body, natural};

const MOST: usize = 24 << 20;

struct Refusing;

// SAFETY: every block it grants comes from System and goes back to it with
// the same layout; a block past MOST is refused with null, as alloc allows.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.size() > MOST {
            return std::ptr::null_mut();
        }
        // SAFETY: the `alloc` request of the caller, passed to System unchanged.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: `p` came from System through `alloc` above, with this layout.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static GLOBAL: Refusing = Refusing;

/// Bits written low first, as VP8L reads them.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    at: u32,
}

impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        for i in 0..count {
            if self.at == 0 {
                self.out.push(0);
            }
            *self.out.last_mut().unwrap() |= (((value >> i) & 1) as u8) << self.at;
            self.at = (self.at + 1) % 8;
        }
    }

    /// A Huffman code of the one symbol `s` (VP8L 3.7.2.1.1, simple).
    fn one_symbol(&mut self, s: u32) {
        self.put(1, 1);
        self.put(0, 1);
        if s < 2 {
            self.put(0, 1);
            self.put(s, 1);
        } else {
            self.put(1, 1);
            self.put(s, 8);
        }
    }
}

/// A 1 by 1 lossless WebP whose meta image is one pixel of red and green
/// 0xFF: group index 0xFFFF, so 65536 groups, from a file of a few bytes.
fn many_groups() -> Vec<u8> {
    let mut b = Bits::default();
    b.put(0x2f, 8);
    b.put(0, 14);
    b.put(0, 14);
    b.put(0, 1);
    b.put(0, 3);
    b.put(0, 1); // no transform
    b.put(0, 1); // no colour cache
    b.put(1, 1); // a meta image
    b.put(0, 3); // of 4 by 4 blocks
    b.put(0, 1); // the meta image: no colour cache, one group
    b.one_symbol(0xFF); // green
    b.one_symbol(0xFF); // red
    b.one_symbol(0); // blue
    b.one_symbol(0); // alpha
    b.one_symbol(0); // distance
    b.out.extend_from_slice(&[0; 8]);
    let payload = b.out;
    let mut riff = b"RIFF".to_vec();
    riff.extend_from_slice(&((4 + 8 + payload.len()) as u32).to_le_bytes());
    riff.extend_from_slice(b"WEBPVP8L");
    riff.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    riff.extend_from_slice(&payload);
    if payload.len() % 2 == 1 {
        riff.push(0);
    }
    riff
}

#[test]
fn a_meta_image_naming_65536_groups_is_refused() {
    let file = many_groups();
    assert!(file.len() < 64, "the whole file is {} bytes", file.len());
    let nat = natural(&file).expect("a VP8L header of 1 by 1");
    assert_eq!(nat, (1, 1));
    assert!(decode_body(&file, nat).is_err());
}
