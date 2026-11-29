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

//! Heap proof for WOFF 1.0 unwrapping, under an allocator that counts what
//! the test thread allocates: a font whose deflated tables expand to more
//! than any face may hold is refused before it is inflated.

#[path = "glyph_heap/counting.rs"]
#[allow(dead_code)]
mod counting;

#[global_allocator]
static COUNTING: counting::Counting = counting::Counting;

use capsule_browser_proofs::browser::fonts::{family_key, ingest_font};

/// Bits written least significant first, as deflate packs them.
struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    fn put(&mut self, value: u32, len: u32) {
        self.acc |= value << self.n;
        self.n += len;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// A Huffman code, which deflate writes most significant bit first.
    fn code(&mut self, code: u32, len: u32) {
        let rev = (0..len).fold(0, |r, i| r | ((code >> i) & 1) << (len - 1 - i));
        self.put(rev, len);
    }
}

/// A zlib stream of `1 + 258 * runs` zero bytes: one literal zero, then
/// `runs` copies of 258 bytes from one back, in one fixed-Huffman block.
fn zeros(runs: usize) -> (Vec<u8>, usize) {
    let mut b = Bits { out: vec![0x78, 0x01], acc: 0, n: 0 };
    b.put(1, 1); // the final block
    b.put(1, 2); // fixed Huffman codes
    b.code(0x30, 8); // literal 0
    for _ in 0..runs {
        b.code(0xc5, 8); // length 258 (symbol 285)
        b.code(0, 5); // distance 1
    }
    b.code(0, 7); // end of block
    if b.n > 0 {
        b.out.push(b.acc as u8);
    }
    let len = 1 + 258 * runs;
    let adler = ((len % 65_521) as u32) << 16 | 1;
    b.out.extend_from_slice(&adler.to_be_bytes());
    (b.out, len)
}

/// A WOFF of `tables` tables, every one the same deflated run of zeros.
fn woff_of_zeros(tables: usize, runs: usize) -> Vec<u8> {
    let (stream, len) = zeros(runs);
    let data_at = 44 + 20 * tables;
    let mut f = Vec::new();
    f.extend_from_slice(b"wOFF");
    f.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    f.extend_from_slice(&((data_at + stream.len()) as u32).to_be_bytes());
    f.extend_from_slice(&(tables as u16).to_be_bytes());
    f.extend_from_slice(&[0; 2]);
    f.extend_from_slice(&((12 + 16 * tables + tables * len) as u32).to_be_bytes());
    f.extend_from_slice(&[0; 24]);
    for t in 0..tables {
        f.extend_from_slice(&[b'z', b'z', b'0' + (t / 10) as u8, b'0' + (t % 10) as u8]);
        f.extend_from_slice(&(data_at as u32).to_be_bytes());
        f.extend_from_slice(&(stream.len() as u32).to_be_bytes());
        f.extend_from_slice(&(len as u32).to_be_bytes());
        f.extend_from_slice(&0u32.to_be_bytes());
    }
    f.extend_from_slice(&stream);
    f
}

#[test]
fn the_deflated_run_inflates_as_written() {
    let (stream, len) = zeros(40);
    assert_eq!(nonos_inflate::zlib(&stream).expect("inflates"), vec![0u8; len]);
}

#[test]
fn a_woff_that_inflates_past_any_face_is_refused_before_it_is_inflated() {
    // 30 tables of about 4 MB each, from a file of about 26 KB.
    let font = woff_of_zeros(30, 15_500);
    assert!(font.len() < 32 * 1024, "{} bytes", font.len());
    let (installed, heap) = counting::measure(|| ingest_font(family_key("woff bomb"), font));
    assert!(!installed);
    assert!(heap.peak < 8 << 20, "held {} bytes at once", heap.peak);
}

fn fixture(file: &str) -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/fonts/");
    std::fs::read(format!("{dir}{file}")).expect("font fixture")
}

#[test]
fn a_real_woff_still_unwraps_to_the_face_it_was_made_from() {
    use capsule_browser_proofs::browser::fonts::measure_text;
    let (w, t) = (family_key("woff geist"), family_key("woff geist ttf"));
    assert!(ingest_font(w, fixture("GeistVariable.woff")));
    assert!(ingest_font(t, fixture("GeistVariable.ttf")));
    let text = "The quick brown fox, AV To 0123";
    for px in [11.0, 16.0, 37.5] {
        let width = measure_text(w, false, false, text, px, 0.0);
        assert!(width > 0);
        assert_eq!(width, measure_text(t, false, false, text, px, 0.0), "at {px}px");
    }
}
