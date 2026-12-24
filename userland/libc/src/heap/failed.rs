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
//! The one line the heap says when it refuses a block: the size asked for, what is
//! in use and its high-water mark, what is mapped of the cap, the largest
//! block the regions could still give, and why the heap did not grow. Made
//! without the heap, on the stack, since the heap has just refused. A
//! program that says in its own words what stops when its heap runs out
//! (`on_refused`) has them said on the next line, with the block and the
//! heap in KiB.

use core::alloc::{GlobalAlloc, Layout};
use core::fmt::Write;
use core::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

use super::growth_map::Why;
use super::regions::Regions;

/// A line held on the stack.
struct Line<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> Write for Line<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let n = s.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

/// The program's own words for a refusal; empty until it gives them.
static WORDS: AtomicPtr<u8> = AtomicPtr::new(core::ptr::null_mut());
static WORDS_LEN: AtomicUsize = AtomicUsize::new(0);

/// The most of a program's words a refusal says.
pub const WORDS_MAX: usize = 200;

/// Give the heap the words it says when it refuses a block, after its own
/// line: what stops, in the program's words. The last words given are
/// said; past WORDS_MAX bytes they are cut.
pub fn on_refused(words: &'static [u8]) {
    WORDS_LEN.store(0, Ordering::Release);
    WORDS.store(words.as_ptr().cast_mut(), Ordering::Release);
    WORDS_LEN.store(words.len().min(WORDS_MAX), Ordering::Release);
}

fn words() -> &'static [u8] {
    let (p, n) = (WORDS.load(Ordering::Acquire), WORDS_LEN.load(Ordering::Acquire));
    if p.is_null() || n == 0 {
        return &[];
    }
    // SAFETY: `p` and `n` came from one `&'static [u8]` in on_refused, `n`
    // no longer than it; the length is cleared before the pointer changes.
    unsafe { core::slice::from_raw_parts(p, n) }
}

/// The program's words, then the block refused and the heap's cap, in KiB.
fn plain(asked: usize, cap: usize) -> Option<Line<256>> {
    let w = words();
    if w.is_empty() {
        return None;
    }
    let mut l = Line { buf: [0; 256], len: w.len() };
    l.buf[..w.len()].copy_from_slice(w);
    let _ = writeln!(l, " ({} KiB asked of a {} KiB heap)", asked.div_ceil(1024), cap >> 10);
    Some(l)
}

/// The largest block of 8-byte alignment `regions` can give now, found by
/// asking: a block that is given is given back at once.
pub fn largest(regions: &Regions, most: usize) -> usize {
    let (mut lo, mut hi) = (0usize, most);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        let Ok(l) = Layout::from_size_align(mid, 8) else { break };
        // SAFETY: a nonzero layout; a block given is given back in it at once.
        let p = unsafe { regions.alloc(l) };
        if p.is_null() {
            hi = mid - 1;
        } else {
            // SAFETY: `p` came from `regions` in `l` just now.
            unsafe { regions.dealloc(p, l) };
            lo = mid;
        }
    }
    lo
}

/// Say on the log that `regions` refused a block of `layout`, and `why`.
pub(super) fn say(regions: &Regions, layout: Layout, why: Why) {
    let s = super::stats::stats();
    let o = core::sync::atomic::Ordering::Relaxed;
    let (mapped, cap) = (super::growth::MAPPED.load(o), super::growth::CAP.load(o));
    let free = largest(regions, mapped);
    let mut l = Line::<192> { buf: [0; 192], len: 0 };
    let _ = writeln!(
        l,
        "[HEAP] refused {} B: used_kb={} peak_kb={} mapped_kb={} cap_kb={} largest_free_kb={} grow={why:?}",
        layout.size(),
        s.used >> 10,
        s.peak >> 10,
        mapped >> 10,
        cap >> 10,
        free >> 10,
    );
    let _ = crate::slice::bytes::debug_line(&l.buf[..l.len]);
    if let Some(p) = plain(layout.size(), cap) {
        let _ = crate::slice::bytes::debug_line(&p.buf[..p.len]);
    }
}
