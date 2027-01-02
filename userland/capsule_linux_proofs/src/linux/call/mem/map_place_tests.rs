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

//! Where a mapping goes, against the device windows the kernel backs nothing
//! in. Programs that pick their addresses at random (V8, the heap of Go) land
//! in one now and then: the mapping was taken and its first commit failed.

use super::map_args::{MAP_FIXED, MAP_FIXED_NOREPLACE};
use super::map_place::{place, Place};
use super::map_req::MapReq;
use crate::linux::abi::errno;
use crate::linux::guest::windows::DEVICE_WINDOWS;
use crate::linux::guest::{window_met, Guest, Region, MMAP_BASE, PAGE};

#[path = "../../../../../../src/hardware/broker/windows.rs"]
mod broker;

fn guest(pid: u32, next: u64) -> Guest {
    Guest { pid, mmap_next: next, ..Guest::default() }
}

fn put(g: &Guest, addr: u64, len: u64, flags: u64) -> Result<Place, i64> {
    place(g, &MapReq { addr, len, prot: 0, flags, fd: u64::MAX, off: 0 })
}

#[test]
fn the_windows_are_the_ones_of_the_broker() {
    let kernel = [
        (broker::USER_MMIO_BASE, broker::USER_MMIO_END),
        (broker::USER_DMA_BASE, broker::USER_DMA_END),
    ];
    assert_eq!(DEVICE_WINDOWS, kernel);
    for (lo, hi) in DEVICE_WINDOWS {
        for at in [lo - 2 * PAGE, lo - PAGE, lo, hi - PAGE, hi] {
            for len in [PAGE, 2 * PAGE, 1 << 40] {
                let met = window_met(at, len).is_some();
                assert_eq!(met, broker::touches_device_window(at, len), "{at:#x} {len:#x}");
            }
        }
    }
}

#[test]
fn a_hint_in_a_window_is_passed_over_and_one_beside_it_is_taken() {
    let g = guest(900, MMAP_BASE);
    let got = put(&g, 0x8c_e2a4_0000, 0x7f000, 0).unwrap();
    assert_eq!((got.at, got.from_cursor), (MMAP_BASE, true));
    for (lo, hi) in DEVICE_WINDOWS {
        assert_eq!(put(&g, lo - PAGE, 2 * PAGE, 0).unwrap().at, MMAP_BASE, "it reaches in");
        assert_eq!(put(&g, lo - PAGE, PAGE, 0).unwrap().at, lo - PAGE);
        assert_eq!(put(&g, hi, PAGE, 0).unwrap().at, hi);
    }
}

#[test]
fn an_exact_address_in_a_window_is_out_of_memory() {
    let g = guest(901, MMAP_BASE);
    for (lo, hi) in DEVICE_WINDOWS {
        for flags in [MAP_FIXED, MAP_FIXED_NOREPLACE] {
            assert_eq!(put(&g, lo, PAGE, flags).err(), Some(errno::ENOMEM));
            assert_eq!(put(&g, hi - PAGE, 2 * PAGE, flags).err(), Some(errno::ENOMEM));
            assert_eq!(put(&g, hi, PAGE, flags).unwrap().at, hi);
        }
    }
}

#[test]
fn the_cursor_steps_past_every_window_a_span_would_meet() {
    let [(low, low_end), (high, high_end)] = DEVICE_WINDOWS;
    assert_eq!(put(&guest(902, low - PAGE), 0, PAGE, 0).unwrap().at, low - PAGE);
    assert_eq!(put(&guest(902, low - PAGE), 0, 2 * PAGE, 0).unwrap().at, low_end);
    assert_eq!(put(&guest(902, MMAP_BASE), 0, 1 << 40, 0).unwrap().at, high_end);
    let mut g = guest(902, low);
    g.regions.push(Region { at: low_end, len: high - low_end, ..Region::default() });
    assert_eq!(put(&g, 0, PAGE, 0).unwrap().at, high_end, "the room between is held");
}

#[test]
fn a_span_given_back_across_a_window_is_not_offered_again() {
    let (low, _) = DEVICE_WINDOWS[0];
    super::map_reuse::freed(903, low, 4 * PAGE);
    assert_eq!(put(&guest(903, MMAP_BASE), 0, PAGE, 0).unwrap().at, MMAP_BASE);
    super::map_reuse::freed(903, low - PAGE, PAGE);
    assert_eq!(put(&guest(903, MMAP_BASE), 0, PAGE, 0).unwrap().at, low - PAGE);
    super::map_reuse::forget(903);
}
