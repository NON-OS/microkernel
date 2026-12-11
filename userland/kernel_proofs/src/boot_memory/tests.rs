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

use std::collections::BTreeMap;

use super::fallback::{clipped, largest, whole_span, LOW};
use super::own_frames_of::frames_in;
use super::table_walk::table_frames;

const MAX: u64 = 1 << 40;

#[test]
fn an_empty_map_gives_no_span_at_all() {
    // Not 0x100000..0x8000_0000, nor any other guess: the boot refuses.
    assert_eq!(whole_span(&clipped(&[], MAX)), None);
    assert_eq!(largest(&clipped(&[], MAX)), None);
    // Usable memory only below 1 MiB is none either.
    assert_eq!(whole_span(&clipped(&[(0x1000, 0x9f000)], MAX)), None);
}

#[test]
fn the_span_and_the_fallback_lie_in_what_the_map_calls_usable() {
    // A 1 GiB q35-like map: no RAM between 0x4000_0000 and 0x8000_0000.
    let map = [(0x1000, 0x9f000), (0x100000, 0x3000_0000), (0x3100_0000, 0x4000_0000)];
    let u = clipped(&map, MAX);
    assert_eq!(u, vec![(LOW, 0x3000_0000), (0x3100_0000, 0x4000_0000)]);
    assert_eq!(whole_span(&u), Some((LOW, 0x4000_0000)));
    let (s, e) = largest(&u).unwrap();
    assert_eq!((s, e), (LOW, 0x3000_0000));
    assert!(u.iter().any(|&(a, b)| a <= s && e <= b), "inside one usable region");
    assert_eq!(whole_span(&clipped(&map, 0x2000_0000)), Some((LOW, 0x2000_0000)));
}

/// Tables as frame -> (index -> entry); a frame not listed cannot be read.
fn reader(t: &BTreeMap<u64, BTreeMap<usize, u64>>) -> impl Fn(u64, usize) -> Option<u64> + '_ {
    move |f, i| t.get(&f).map(|e| e.get(&i).copied().unwrap_or(0))
}

#[test]
fn every_live_table_is_found_and_no_mapped_page_is_taken_for_one() {
    let mut t = BTreeMap::new();
    t.insert(0x1000, BTreeMap::from([(0, 0x2003), (511, 0x3003), (510, 0x1003)])); // PML4, recursive 510
    t.insert(0x2000, BTreeMap::from([(0, 0x4003), (1, 0x4000_0083)])); // PDPT: a PD, a 1 GiB page
    t.insert(0x3000, BTreeMap::from([(0, 0x5003)]));
    t.insert(0x4000, BTreeMap::from([(0, 0x6003), (1, 0x20_0083), (2, 0x7002)])); // PD: PT, 2 MiB, not present
    t.insert(0x5000, BTreeMap::from([(0, 0x8003)]));
    let got = table_frames(0x1000 | 0x18, &reader(&t)).unwrap();
    assert_eq!(got, vec![0x1000, 0x2000, 0x3000, 0x4000, 0x5000, 0x6000, 0x8000]);
    let mut missing = t.clone();
    missing.remove(&0x3000);
    assert_eq!(table_frames(0x1000, &reader(&missing)), None, "an unreadable table fails the walk");
}

#[test]
fn the_bitmap_and_image_frames_are_all_found() {
    let tr = |va: u64| if va >= 0xA000 { None } else { Some(va + 0x10_0000) };
    let got = frames_in(0x1800, 0x2000, (0x5000, 0xC000), &tr).unwrap();
    // Bitmap 0x1800..0x3800: three pages; image 0x5000..0xA000 backed, rest not.
    let want: Vec<u64> = [0x1000, 0x2000, 0x3000, 0x5000, 0x6000, 0x7000, 0x8000, 0x9000]
        .iter()
        .map(|v| v + 0x10_0000)
        .collect();
    assert_eq!(got, want);
    assert_eq!(frames_in(0x9000, 0x2000, (0, 0), &tr), None, "an unbacked bitmap page refuses");
}
