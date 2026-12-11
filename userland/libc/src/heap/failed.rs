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
//! without the heap, on the stack, since the heap has just refused.

use core::alloc::{GlobalAlloc, Layout};
use core::fmt::Write;

use super::growth_map::Why;
use super::regions::Regions;

/// A line held on the stack.
struct Line {
    buf: [u8; 192],
    len: usize,
}

impl Write for Line {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let n = s.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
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
    let mut l = Line { buf: [0; 192], len: 0 };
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
}
