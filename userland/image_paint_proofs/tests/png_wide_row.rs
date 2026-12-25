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
//! A PNG one row high and millions of pixels wide is refused, not the end
//! of the process, when the heap cannot hold its scanlines: at sixteen bits
//! a channel a row of four million pixels is 32 MB, twice the output it
//! fills. This binary's allocator refuses any one block past 24 MiB, as a
//! capsule heap would, to show it.
use std::alloc::{GlobalAlloc, Layout, System};

use nonos_toolkit::image::png::decoder::decode_png_argb8888;
use nonos_toolkit::image::types::DecodeError;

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

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

/// A PNG `width` by 1, RGBA at sixteen bits, whose IDAT is an empty stored
/// zlib block and then `pad` zero bytes: the header alone sizes the
/// scanlines, and the padding makes the stream long enough that it could
/// inflate to them, so the decoder goes on to hold them.
fn wide(width: u32, pad: usize) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = width.to_be_bytes().to_vec();
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&[16, 6, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &ihdr);
    let mut z = vec![0x78, 0x01, 0x01, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x01];
    z.resize(z.len() + pad, 0);
    chunk(&mut png, b"IDAT", &z);
    chunk(&mut png, b"IEND", &[]);
    png
}

#[test]
fn a_row_the_heap_cannot_hold_refuses_the_image() {
    // 32 MB of scanline needs at least 31,008 bytes of deflate stream.
    let mut out = vec![0u32; 4_000_000];
    assert_eq!(
        decode_png_argb8888(&wide(4_000_000, 32 << 10), &mut out),
        Err(DecodeError::OutputTooSmall)
    );
}

#[test]
fn a_stream_too_short_for_its_rows_refuses_before_holding_them() {
    // The same header with only the empty block: no deflate stream of 11
    // bytes inflates to 32 MB, so the image is refused as cut short and the
    // allocator, which would refuse the row, is never asked for it.
    let mut out = vec![0u32; 4_000_000];
    assert_eq!(decode_png_argb8888(&wide(4_000_000, 0), &mut out), Err(DecodeError::Truncated));
}

#[test]
fn a_row_the_heap_holds_still_decodes_as_far_as_its_data() {
    // A narrow image of the same form: its scanlines are reserved, and the
    // empty IDAT then ends it short.
    let mut out = vec![0u32; 64];
    assert_eq!(decode_png_argb8888(&wide(64, 0), &mut out), Err(DecodeError::Truncated));
}
