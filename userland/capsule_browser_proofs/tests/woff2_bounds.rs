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
//! A WOFF2 header is held to what install admits before its directory is
//! walked or its stream unpacked: a count of thousands of tables is refused
//! without a panic, and a stream past the largest font is refused before it
//! is decompressed. This binary counts the heap a refusal takes to show it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use capsule_browser_proofs::browser::fonts::{family_key, ingest_font};

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator with the layout it came
// with; the counters only add and take away sizes, and touch no block.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(now, Ordering::SeqCst);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// A UIntBase128 (WOFF2 6.1.1): seven bits a byte, high first.
fn base128(mut n: u32, out: &mut Vec<u8>) {
    let mut bytes = vec![(n & 0x7f) as u8];
    n >>= 7;
    while n > 0 {
        bytes.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    bytes.reverse();
    out.extend_from_slice(&bytes);
}

/// `raw` as a brotli stream of one uncompressed meta-block and an empty
/// last one (RFC 7932 9.2): WBITS 16, then ISLAST 0, four nibbles of
/// MLEN - 1 and ISUNCOMPRESSED 1, padded to a byte.
fn stored_brotli(raw: &[u8]) -> Vec<u8> {
    assert!(!raw.is_empty() && raw.len() <= 1 << 16);
    let head: u32 = ((raw.len() as u32 - 1) << 4) | (1 << 20);
    let mut out = head.to_le_bytes()[..3].to_vec();
    out.extend_from_slice(raw);
    out.push(0x03);
    out
}

/// A WOFF2 of a 52-byte head and `extra` tables of the custom tags
/// `x` and a count, each `extra_len` bytes long, all of zeros.
fn woff2(extra: u32, extra_len: u32, stream: &[u8]) -> Vec<u8> {
    let mut dir = vec![0x01];
    base128(52, &mut dir);
    for i in 0..extra {
        dir.push(63);
        dir.extend_from_slice(&(0x7800_0000 | i).to_be_bytes());
        base128(extra_len, &mut dir);
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"wOF2");
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&((extra + 1) as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    out.extend_from_slice(&(stream.len() as u32).to_be_bytes());
    out.extend_from_slice(&[0; 24]);
    out.extend_from_slice(&dir);
    out.extend_from_slice(stream);
    let len = out.len() as u32;
    out[8..12].copy_from_slice(&len.to_be_bytes());
    out
}

#[test]
fn a_header_naming_thousands_of_tables_is_refused_without_a_panic() {
    // 4096 tables once laid out a header whose u16 arithmetic overflowed.
    let font = woff2(4095, 0, &stored_brotli(&[0u8; 52]));
    let key = family_key("woff2 table count proof");
    assert!(!ingest_font(key, font));
}

#[test]
fn a_stream_past_the_largest_font_is_refused_before_it_is_unpacked() {
    // A head and 48 tables of 64 KiB: three megabytes, past the two
    // install admits, in a stream of stored meta-blocks.
    let mut stream = Vec::new();
    let head: u32 = (51 << 4) | (1 << 20);
    stream.extend_from_slice(&head.to_le_bytes()[..3]);
    stream.extend_from_slice(&[0u8; 52]);
    for _ in 0..48 {
        // ISLAST 0, MNIBBLES 0, MLEN - 1 = 0xFFFF, ISUNCOMPRESSED 1.
        let block: u32 = (0xFFFF << 3) | (1 << 19);
        stream.extend_from_slice(&block.to_le_bytes()[..3]);
        stream.extend_from_slice(&[0u8; 1 << 16]);
    }
    stream.push(0x03);
    let font = woff2(48, 1 << 16, &stream);
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    assert!(!ingest_font(family_key("woff2 size proof"), font));
    let grew = PEAK.load(Ordering::SeqCst).saturating_sub(before);
    assert!(grew < 1 << 20, "refusing took {grew} bytes");
}
