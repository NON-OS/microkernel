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

//! Where the bytes of a memfd are found: from the offset it was mapped at, nowhere
//! once unmapped or mapped again for another, through splits and remaps.

use super::{span, PAGE};
use crate::memfd_spans::{cut, grown, moved, reach, record, resolve};

/// A pool whose memfd the client mapped from a file offset: its buffers are
/// read from where those bytes landed, and nothing before or past them.
#[test]
fn a_pool_mapped_at_an_offset_is_found_from_that_offset() {
    let mut s = Vec::new();
    assert!(record(&mut s, span(7, 0x10_0000, 4 * PAGE, 2 * PAGE)));
    assert_eq!(resolve(&s, 7, 2 * PAGE, PAGE), Some(0x10_0000));
    assert_eq!(resolve(&s, 7, 3 * PAGE, 3 * PAGE), Some(0x10_1000));
    assert_eq!(resolve(&s, 7, 0, PAGE), None, "before the mapping");
    assert_eq!(resolve(&s, 7, 5 * PAGE, 2 * PAGE), None, "past its end");
    assert_eq!(reach(&s, 7), Some(6 * PAGE));
    assert_eq!(resolve(&s, 8, 2 * PAGE, PAGE), None, "another memfd");
}

/// Qt replacing a buffer as a window is resized: its mapping is gone before
/// the bridge reads the create_pool. Nothing is found, so nothing is read,
/// and the pool is made all the same (shm.rs).
#[test]
fn a_memfd_unmapped_before_its_pool_is_read_is_found_nowhere() {
    let mut s = Vec::new();
    record(&mut s, span(3, 0x40_0000, 16 * PAGE, 0));
    s = cut(&s, 0x40_0000, 16 * PAGE);
    assert_eq!(resolve(&s, 3, 0, PAGE), None);
    assert_eq!(reach(&s, 3), None);
}

/// The address an old pool was read at, mapped again for a wider one: the
/// old buffer no longer finds it, so it is never read at its own stride over
/// the rows of the new pool.
#[test]
fn an_address_mapped_again_for_another_memfd_is_not_the_old_ones() {
    let (a, len) = (0x80_0000, 64 * PAGE);
    let mut s = Vec::new();
    record(&mut s, span(1, a, len, 0));
    s = cut(&s, a, len);
    record(&mut s, span(2, a, len * 2, 0));
    assert_eq!(resolve(&s, 1, 0, PAGE), None, "the old pool reads nothing");
    assert_eq!(resolve(&s, 2, 0, PAGE), Some(a));
    // MAP_FIXED over it without an unmap first: the record itself replaces.
    let mut s = Vec::new();
    record(&mut s, span(1, a, len, 0));
    record(&mut s, span(2, a, len, 0));
    assert_eq!(resolve(&s, 1, 0, PAGE), None);
    assert_eq!(s.len(), 1);
}

/// An unmap of the head of a span, middle or tail leaves the rest naming the file
/// bytes it maps.
#[test]
fn a_split_span_keeps_its_file_offsets() {
    let a = 0x100_0000;
    let mut s = Vec::new();
    record(&mut s, span(9, a, 8 * PAGE, 0));
    s = cut(&s, a + 2 * PAGE, 2 * PAGE);
    assert_eq!(resolve(&s, 9, 0, 2 * PAGE), Some(a));
    assert_eq!(resolve(&s, 9, 4 * PAGE, 4 * PAGE), Some(a + 4 * PAGE));
    assert_eq!(resolve(&s, 9, PAGE, 4 * PAGE), None, "across the hole");
    s = cut(&s, a, PAGE);
    assert_eq!(resolve(&s, 9, PAGE, PAGE), Some(a + PAGE));
    assert_eq!(resolve(&s, 9, 0, PAGE), None);
    s = cut(&s, a + 7 * PAGE, PAGE);
    assert_eq!(resolve(&s, 9, 6 * PAGE, PAGE), Some(a + 6 * PAGE));
    assert_eq!(resolve(&s, 9, 7 * PAGE, PAGE), None);
}

/// libwayland-cursor maps a grown pool again: the latest mapping is read.
#[test]
fn the_latest_mapping_of_a_memfd_is_the_one_read() {
    let mut s = Vec::new();
    record(&mut s, span(4, 0x20_0000, 2 * PAGE, 0));
    record(&mut s, span(4, 0x30_0000, 4 * PAGE, 0));
    assert_eq!(resolve(&s, 4, 0, PAGE), Some(0x30_0000));
    assert_eq!(resolve(&s, 4, 0, 4 * PAGE), Some(0x30_0000));
    assert_eq!(reach(&s, 4), Some(4 * PAGE));
}

/// mremap: grown in place reaches further into the file; moved, the spans
/// go with it and the grown end is the same mapping.
#[test]
fn a_remapped_memfd_is_followed() {
    let a = 0x50_0000;
    let mut s = vec![span(5, a, 2 * PAGE, PAGE)];
    grown(&mut s, a, 2 * PAGE, 2 * PAGE);
    assert_eq!(resolve(&s, 5, PAGE, 4 * PAGE), Some(a));
    let to = 0x90_0000;
    let mut s = vec![span(5, a, 2 * PAGE, PAGE)];
    let at_new = moved(&s, a, 2 * PAGE, to, 3 * PAGE);
    s = cut(&s, a, 2 * PAGE);
    at_new.into_iter().for_each(|x| assert!(record(&mut s, x)));
    assert_eq!(resolve(&s, 5, PAGE, 3 * PAGE), Some(to));
    assert_eq!(resolve(&s, 5, PAGE, PAGE), Some(to));
}
