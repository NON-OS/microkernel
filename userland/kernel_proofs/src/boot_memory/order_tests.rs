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

use std::cell::RefCell;

use super::boot_ranges::{cmdline_len, ranges, Stood, CMDLINE_MAX};
use super::bring_up::{bring_up, Refusal, Steps};
use super::fallback::LOW;

/// bring_up over steps that record what they were asked: `takes` says
/// which spans the allocator accepts, `found` whether the boot frames were.
type Run = (Result<(u64, u64), Refusal>, Vec<(u64, u64)>, bool);

fn run(raw: &[(u64, u64)], max: u64, takes: &dyn Fn((u64, u64)) -> bool, found: bool) -> Run {
    let asked = RefCell::new(Vec::new());
    let mut reserved = false;
    let r = bring_up(
        raw,
        max,
        u64::MAX,
        Steps {
            manage: &mut |r| {
                asked.borrow_mut().push(r);
                takes(r)
            },
            reserve_boot: &mut || {
                reserved = true;
                found
            },
            say: &mut |_| {},
        },
    );
    (r, asked.into_inner(), reserved)
}

const MAP: [(u64, u64); 2] = [(0x1000, 0x2000_0000), (0x2_0000_0000, 0x40_0000_0000)];
const MAX: u64 = 0x3_0000_0000;

#[test]
fn no_usable_memory_stops_before_the_allocator_is_asked() {
    let (r, asked, reserved) = run(&[(0x1000, 0x9f000)], MAX, &|_| true, true);
    assert_eq!(r, Err(Refusal::NoUsableMemory));
    assert!(asked.is_empty() && !reserved);
}

#[test]
fn the_whole_span_then_the_boot_frames() {
    let (r, asked, reserved) = run(&MAP, MAX, &|_| true, true);
    assert_eq!(r, Ok((LOW, MAX)));
    assert_eq!(asked, vec![(LOW, MAX)]);
    assert!(reserved);
}

#[test]
fn boot_frames_that_cannot_be_found_stop_the_boot() {
    let (r, _, reserved) = run(&MAP, MAX, &|_| true, false);
    assert!(reserved);
    assert_eq!(r, Err(Refusal::TablesUnreadable));
}

#[test]
fn the_fallback_is_the_largest_region_as_clipped() {
    // Clipped to MAX the high region is 4 GiB, the largest; unclipped it
    // would run to 0x40_0000_0000, memory the allocator must never manage.
    let whole = (LOW, MAX);
    let (r, asked, _) = run(&MAP, MAX, &|s| s != whole, true);
    assert_eq!(r, Ok((0x2_0000_0000, MAX)));
    assert_eq!(asked, vec![whole, (0x2_0000_0000, MAX)]);
    let (r, _, reserved) = run(&MAP, MAX, &|_| false, true);
    assert_eq!(r, Err(Refusal::AllocatorRefused));
    assert!(!reserved);
}

#[test]
fn the_command_line_is_kept_to_its_last_page() {
    let line = |at: u64| move |a: u64| Some(if a < at + 5000 { b'x' } else { 0 });
    assert_eq!(cmdline_len(0x10_0800, &line(0x10_0800)), 5001);
    assert_eq!(cmdline_len(0, &|_| Some(b'x')), CMDLINE_MAX, "no NUL by the cap");
    assert_eq!(cmdline_len(0, &|a| (a < 3).then_some(b'x')), CMDLINE_MAX, "unreadable");
    let s = Stood {
        sp: 0x50_8123,
        handoff: (0xffff_8000_0000_1000, 0x800),
        mmap: (0x7000, 48 * 40),
        cmdline: (0x10_0800, 5001),
        modules: (0x9010, 48),
    };
    let (virt, phys) = ranges(&s);
    assert_eq!(virt, vec![(0x4F_8000, 0x51_8000), (0xffff_8000_0000_1000, 0xffff_8000_0000_2000)]);
    assert_eq!(phys, vec![(0x7000, 0x8000), (0x10_0000, 0x10_2000), (0x9000, 0xA000)]);
    let none = Stood { cmdline: (0, 0), modules: (0, 0), ..s };
    assert_eq!(ranges(&none).1, vec![(0x7000, 0x8000)], "no address, nothing kept");
}
