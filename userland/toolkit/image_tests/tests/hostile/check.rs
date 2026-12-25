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

//! One case through one decoder: no panic, the heap it takes beyond the
//! caller's output counted on this thread alone, the time it takes, and
//! what it leaves on screen.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use nonos_toolkit::font::ttf::{
    ascent_with, builtin_face, clear_glyph_cache, draw_text_with, face_or_builtin,
    line_height_with, measure_with, FaceFrom, FontRef, GLYPH_CACHE_BUDGET, MAX_GLYPH_AREA,
};
use nonos_toolkit::image::shown::{
    decode_or_placeholder, Kind, Shown, PLACEHOLDER_EDGE, PLACEHOLDER_FILL,
};

use super::Want;

struct Counting;

thread_local! {
    static LIVE: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: every block comes from System and goes back to it with the same
// layout; this allocator only counts, on the thread that asks.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = LIVE.try_with(|c| {
            c.set(c.get() + l.size());
            let _ = PEAK.try_with(|p| p.set(p.get().max(c.get())));
        });
        // SAFETY: the caller's request, passed to System unchanged.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = LIVE.try_with(|c| c.set(c.get().saturating_sub(l.size())));
        // SAFETY: `p` came from System.alloc with this same layout.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The output every picture case decodes into: 65536 pixels, 256 KiB.
pub const OUT_PX: usize = 1 << 16;
/// The box the placeholder is painted in.
const BOX: (u32, u32) = (64, 48);
/// What a decoder may take from the heap beyond the output it is handed.
/// The widest row that output admits (2^16 pixels of 16-bit RGBA,
/// 512 KiB) held twice, as the PNG decoder holds its two scanlines, and a
/// megabyte more for windows and tables.
pub const PICTURE_HEAP: usize = 2 * 8 * OUT_PX + (1 << 20);
/// A PNG decoder holds two scanlines, never more than its stream could
/// inflate to (deflate writes at most 1032 bytes for each byte it reads),
/// and a 32 KiB window with its tables; so beside the output bound, a PNG
/// may take twice 1032 bytes for each byte of the file, and 64 KiB more.
fn png_heap(file: usize) -> usize {
    (2 * 1032 * file + (64 << 10)).min(PICTURE_HEAP)
}
/// What drawing in a face may take: the glyph cache to its budget, the
/// float accumulator of the largest glyph box rasterised, and a megabyte.
pub const FONT_HEAP: usize = GLYPH_CACHE_BUDGET + 4 * MAX_GLYPH_AREA as usize + (1 << 20);
/// Longest any one case may run. Generous for an unoptimised build; a
/// decoder that loops on its input runs for ever, not for seconds.
const TIME: Duration = Duration::from_secs(5);

thread_local! {
    static OUT: RefCell<Vec<u32>> = RefCell::new(vec![0; OUT_PX]);
}

/* Run `f`, return its value, the heap it took past what it found, and its
 * time; a panic fails the case by name. */
fn measured<T>(name: &str, f: impl FnOnce() -> T) -> (T, usize, Duration) {
    let base = LIVE.with(|c| c.get());
    PEAK.with(|p| p.set(base));
    let t = Instant::now();
    let got = catch_unwind(AssertUnwindSafe(f));
    let took = t.elapsed();
    let peak = PEAK.with(|p| p.get()) - base;
    match got {
        Ok(v) => (v, peak, took),
        Err(_) => panic!("{name}: the decoder panicked"),
    }
}

/* The plain placeholder as the box must hold it: the edge colour on its
 * outer ring of pixels, the fill colour inside. */
fn placeholder() -> Vec<u32> {
    let (w, h) = (BOX.0 as usize, BOX.1 as usize);
    (0..w * h)
        .map(|i| match (i % w, i / w) {
            (0, _) | (_, 0) => PLACEHOLDER_EDGE,
            (x, y) if x == w - 1 || y == h - 1 => PLACEHOLDER_EDGE,
            _ => PLACEHOLDER_FILL,
        })
        .collect()
}

pub fn picture(kind: Kind, name: &str, bytes: &[u8], want: Want) {
    OUT.with(|o| {
        let out = &mut *o.borrow_mut();
        out.iter_mut().for_each(|p| *p = 0x0123_4567);
        let (shown, heap, took) =
            measured(name, || decode_or_placeholder(kind, bytes, out, BOX.0, BOX.1));
        assert!(heap <= PICTURE_HEAP, "{kind:?} {name}: {heap} heap bytes");
        if kind == Kind::Png {
            assert!(
                heap <= png_heap(bytes.len()),
                "{name}: {heap} heap bytes from a {}-byte file",
                bytes.len()
            );
        }
        assert!(took <= TIME, "{kind:?} {name}: {took:?}");
        match (shown, want) {
            (Shown::Picture(_), Want::Refused) => {
                panic!("{kind:?} {name}: drawn, should be refused")
            }
            (Shown::Placeholder(e), Want::Drawn) => {
                panic!("{kind:?} {name}: refused ({e:?}), should be drawn")
            }
            (Shown::Picture(s), _) => assert!(s.pixel_count() <= OUT_PX as u64, "{name}: {s:?}"),
            (Shown::Placeholder(_), _) => {
                let plain = placeholder();
                assert!(
                    out[..plain.len()] == plain[..],
                    "{kind:?} {name}: the box is not the plain placeholder"
                );
            }
        }
    });
}

const TEXT: &str = "AB BA ΩA \u{10FFFF}";
const SIZES: [f32; 4] = [12.0, 48.0, 300.0, 2000.0];

/* Every size of TEXT in a face, as metrics and as pixels. */
fn draw(f: &FontRef<'_>) -> Vec<u32> {
    let (w, h) = (256u32, 64u32);
    let mut buf = vec![0u32; (w * h) as usize];
    for px in SIZES {
        let _ = (measure_with(f, TEXT, px), line_height_with(f, px), ascent_with(f, px));
        draw_text_with(f, &mut buf, w as usize, w, h, 2, 2, TEXT, 0xFFFF_FFFF, px);
    }
    buf
}

pub fn font(name: &str, bytes: &[u8], want: Want) {
    clear_glyph_cache();
    let ((from, px), heap, took) = measured(name, || {
        let (f, from) = face_or_builtin(bytes, false).expect("the built-in face");
        (from, draw(&f))
    });
    clear_glyph_cache();
    assert!(heap <= FONT_HEAP, "font {name}: {heap} heap bytes");
    assert!(took <= TIME, "font {name}: {took:?}");
    match (from, want) {
        (FaceFrom::Given, Want::Refused) => panic!("font {name}: kept, should be refused"),
        (FaceFrom::Builtin, Want::Drawn) => panic!("font {name}: refused, should be kept"),
        (FaceFrom::Builtin, _) => {
            let plain = draw(builtin_face(false, false).expect("the built-in face"));
            clear_glyph_cache();
            assert!(px == plain, "font {name}: refused, yet not drawn in the built-in face");
        }
        (FaceFrom::Given, _) => {}
    }
}
