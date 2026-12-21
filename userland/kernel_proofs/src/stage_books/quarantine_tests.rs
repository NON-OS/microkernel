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

//! Conditions 7 and 12 of the reviews: the free of a run goes through the
//! free the kernel asks, `free_zeroed_reported` of the allocator, over a host
//! map: the books zeroed the run, the free zeroes nothing.
//! `Kept`, `DoubleFree` and `RangeBeyondManaged` each leave the books and the
//! account at 0 and write the line of the alloc page; a refusal adds its
//! frames to `STAGE_LOST`. No line carries a physical address.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::flow::finish;
use super::stage::flow_call::{claim, imprint, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;
use crate::memory::phys::alloc_support::{Host as MapHold, Map, BASE, PAGE};
use crate::memory::phys::allocator::free_zeroed_reported;
use crate::memory::phys::quarantine;

/// A run of 16 frames at `BASE` freed by the zeroed free over `map`, the
/// quarantine holding it when `held`; the lines written and the frames lost.
fn freed_over(mut map: Map, held: bool, child: u32) -> (Vec<String>, usize) {
    quarantine::clear();
    let mut h = Host::new();
    h.next = BASE;
    h.free_with = Some(Box::new(move |start, pages| {
        if held {
            quarantine::hold(start, pages as u64 * PAGE);
        }
        free_zeroed_reported(&mut MapHold::new(&mut map), start, pages)
    }));
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 3, &a, (Class::Broker, pages(16))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert_eq!(claim(&mut h, &t, 1 << 20, 0), Ok(BASE));
    imprint(&mut h, &t, child, [0xab; 32]);
    finish(&mut h, t);
    assert_eq!(h.books.entries(), 0);
    assert_eq!((h.books.class_entries, h.books.class_frames), ([0; 3], [0; 3]));
    assert_eq!((a.charge().entries, a.charge().frames), ([0; 3], [0; 3]));
    assert!(h.lines.iter().all(|l| !l.contains("0x")), "{:?}", h.lines);
    quarantine::clear();
    (h.lines, h.books.lost)
}

#[test]
fn a_run_kept_by_the_quarantine_writes_the_integrity_line() {
    let (lines, lost) = freed_over(Map::of(&[true; 32]), true, 42);
    let line = format!(
        "[STAGE-INTEGRITY] run kept by quarantine pages=16 spawn=42 measurement={}",
        "ab".repeat(32)
    );
    assert_eq!((lines, lost), (vec![line], 0));
}

#[test]
fn a_double_free_is_lost_and_told() {
    let (lines, lost) = freed_over(Map::new(32), false, 0);
    assert_eq!(lines, vec!["[STAGE] free refused DoubleFree pages=16 lost=16"]);
    assert_eq!(lost, 16);
}

#[test]
fn a_run_beyond_the_map_is_lost_and_told() {
    let (lines, lost) = freed_over(Map::of(&[true; 8]), false, 0);
    assert_eq!(lines, vec!["[STAGE] free refused RangeBeyondManaged pages=16 lost=16"]);
    assert_eq!(lost, 16);
}

#[test]
fn a_run_freed_writes_no_line_and_frees_every_frame() {
    let (lines, lost) = freed_over(Map::of(&[true; 32]), false, 0);
    assert_eq!((lines.len(), lost), (0, 0));
}

#[test]
fn lost_frames_add_up_over_refusals() {
    let mut h = Host::new();
    h.free_with = Some(Box::new(|_, _| {
        crate::memory::phys::allocator::FreeReport::Refused(
            crate::memory::phys::error::PhysAllocError::DoubleFree,
        )
    }));
    let a = StageAccount::open().expect("a token");
    for (pid, n) in [(1u32, 16usize), (2, 20)] {
        let t = take(&mut h, pid, &a, (Class::Spawn, pages(n))).expect("room");
        assert!(pace(&mut h, &t).is_ok());
        assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
        finish(&mut h, t);
    }
    assert_eq!(h.books.lost, 36);
    assert_eq!(
        h.lines.last().map(String::as_str),
        Some("[STAGE] free refused DoubleFree pages=20 lost=36")
    );
}
