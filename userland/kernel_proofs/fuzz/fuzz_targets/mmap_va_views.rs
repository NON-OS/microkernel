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

//! Any run of reserves and releases on the mmap allocator of a process, the
//! kernel src/process/mmap_va/ mounted unchanged, held to a model of
//! the ranges handed out. The release of a surface view (`release_guarded`) gives
//! back a range only when it is a live guarded range of exactly that base
//! and length; a plain release only an exact live range of either kind. No
//! range handed out, guards included, ever overlaps another, and once every
//! range is back the next reserve starts at the first address of the allocator.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[allow(clippy::new_without_default, dead_code)]
#[path = "../../../../src/process/mmap_va/mod.rs"]
mod mmap_va;
use mmap_va::MmapVa;

#[path = "mmap_va_model.rs"]
mod model;
use model::{disjoint, plain_ok, take, Live, PAGE};

fuzz_target!(|data: &[u8]| {
    let mut va = MmapVa::new();
    let mut live: Vec<Live> = Vec::new();
    let mut first = None;
    for op in data.chunks_exact(3).take(512) {
        let pages = u64::from(op[1] % 16);
        let pick = usize::from(op[2]);
        match op[0] % 6 {
            0 | 1 => {
                let guarded = op[0] % 6 == 1;
                let got = if guarded { va.reserve_guarded(pages) } else { va.reserve(pages) };
                assert_eq!(got.is_some(), pages != 0, "reserve of {pages} pages");
                if let Some(base) = got {
                    assert_eq!(base % PAGE, 0);
                    first.get_or_insert(base - u64::from(guarded) * PAGE);
                    live.push(Live { base, pages, guarded });
                }
            }
            2 | 3 => {
                // A release at the base of a live range, its length right or off by some.
                let Some(&r) = live.get(pick % live.len().max(1)) else { continue };
                let pages = if op[0] % 6 == 2 { r.pages } else { r.pages + 1 + pages };
                if op[1] & 0x80 != 0 {
                    let want = pages == r.pages && r.guarded;
                    assert_eq!(va.release_guarded(r.base, pages), want, "{r:?} as a view of {pages}");
                    if want {
                        live.retain(|l| l.base != r.base);
                    }
                } else {
                    let want = plain_ok(&live, r.base, pages);
                    assert_eq!(va.release(r.base, pages), want, "{r:?} released as {pages} pages");
                    if want {
                        take(&mut live, r.base, pages);
                    }
                }
            }
            4 => {
                // A guard page, a page inside a range or one past it: never a
                // view base, and a plain release there only of plain pages.
                let Some(&r) = live.get(pick % live.len().max(1)) else { continue };
                let off = [r.base.wrapping_sub(PAGE), r.base + PAGE, r.base + r.pages * PAGE];
                let at = off[usize::from(op[1]) % 3];
                if live.iter().any(|l| l.base == at) {
                    continue;
                }
                assert!(!va.release_guarded(at, r.pages), "{r:?} given back at {at:#x}");
                let want = plain_ok(&live, at, r.pages);
                assert_eq!(va.release(at, r.pages), want, "{r:?} at {at:#x}");
                if want {
                    take(&mut live, at, r.pages);
                }
            }
            _ => {
                // An address never handed out.
                let at = u64::from(op[1]) * PAGE + u64::from(op[2]);
                assert!(!va.release_guarded(at, pages.max(1)));
                assert!(!va.release(at, pages.max(1)));
            }
        }
        assert!(disjoint(&live), "{live:?}");
    }
    for r in live.drain(..) {
        assert!(va.release(r.base, r.pages), "{r:?} not given back at the end");
    }
    if let Some(first) = first {
        assert_eq!(va.reserve(1), Some(first), "the allocator kept a range");
    }
});
