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

//! No span or lookup wraps, a remap included, and over any record and cut an
//! address found is the memfd, at the offset asked, whole.

use super::{span, PAGE};
use crate::memfd_spans::{cut, grown, moved, record, resolve, MemfdSpan};
use crate::tests::random::Regs;

/// Offsets and lengths are those of the guest: none that wraps is recorded or found.
#[test]
fn no_span_or_lookup_wraps() {
    let mut s = Vec::new();
    assert!(!record(&mut s, span(1, u64::MAX - PAGE, 2 * PAGE, 0)));
    assert!(!record(&mut s, span(1, 0x1000, 2 * PAGE, u64::MAX - PAGE)));
    assert!(!record(&mut s, span(1, 0x1000, 0, 0)));
    assert!(s.is_empty());
    record(&mut s, span(1, 0x1000, PAGE, 0));
    assert_eq!(resolve(&s, 1, u64::MAX, 2), None);
    assert_eq!(resolve(&s, 1, 1, u64::MAX), None);
}

/// A span grown or moved by mremap keeps what `record` holds: neither its
/// end nor its file end wraps, so a later unmap inside it cuts it in place.
#[test]
fn a_remap_never_makes_a_span_that_wraps() {
    let near = u64::MAX - 0x1fff;
    let mut s = vec![span(1, 0x10_0000, PAGE, near)];
    grown(&mut s, 0x10_0000, PAGE, 3 * PAGE);
    assert_eq!(s, vec![span(1, 0x10_0000, PAGE, near)]);
    let mut s = vec![span(1, u64::MAX - 2 * PAGE, PAGE, 0)];
    grown(&mut s, u64::MAX - 2 * PAGE, PAGE, 4 * PAGE);
    assert_eq!(s[0].len, PAGE);
    let s = vec![span(1, 0x10_0000, PAGE, near)];
    assert!(moved(&s, 0x10_0000, PAGE, 0x20_0000, 4 * PAGE).is_empty());
    assert!(moved(&s, 0x10_0000, PAGE, u64::MAX - PAGE / 2, PAGE).is_empty());
    let s = vec![span(1, 0x10_0000, PAGE, near)];
    assert_eq!(moved(&s, 0x10_0000, PAGE, 0x20_0000, PAGE), vec![span(1, 0x20_0000, PAGE, near)]);
    for x in moved(&s, 0x10_0000, PAGE, 0x20_0000, PAGE) {
        assert!(x.at.checked_add(x.len).is_some() && x.off.checked_add(x.len).is_some());
        let _ = cut(&[x], x.at + 1, 1);
    }
}

/// Over any record and cut: spans never overlap, and an address found lies
/// inside a span of that memfd, at the file offset asked for, the whole
/// length within it.
#[test]
fn a_found_address_is_always_the_memfds_own() {
    let mut r = Regs::new(0x5A4D_F00D);
    for _ in 0..2_000 {
        let mut s: Vec<MemfdSpan> = Vec::new();
        for _ in 0..24 {
            let at = r.small(64) * PAGE;
            let len = (r.small(8) + 1) * PAGE;
            match r.small(3) {
                0 => s = cut(&s, at, len),
                _ => {
                    let id = r.small(4) as u32;
                    let _ = record(&mut s, span(id, at, len, r.small(8) * PAGE));
                }
            }
            for (i, x) in s.iter().enumerate() {
                for y in &s[i + 1..] {
                    assert!(x.at + x.len <= y.at || y.at + y.len <= x.at, "{x:?} {y:?}");
                }
            }
        }
        for _ in 0..32 {
            let (id, off, len) = (r.small(4) as u32, r.small(16) * 512, r.small(4) * 1000 + 1);
            if let Some(at) = resolve(&s, id, off, len) {
                let hit = s.iter().any(|x| {
                    x.id == id
                        && x.at <= at
                        && at + len <= x.at + x.len
                        && x.off + (at - x.at) == off
                });
                assert!(hit, "{id} {off} {len} at {at:#x} in {s:?}");
            }
        }
    }
}
