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

//! A run whose program did not read is said to be short of memory only
//! when its heap was the small one and too small for the program, and the
//! notice names what it needs and what is free within what the shell shows.

use crate::linux::run_room::{short, words, Short, BESIDE, NOTICE_MAX, SPARE_MIB};

const MIB: u64 = 1 << 20;
const RUN_HEAP: u64 = 64 * MIB;

#[test]
fn telegram_in_the_run_heap_is_short_with_what_is_free() {
    let s = short(101_873_896, RUN_HEAP, false, Some(1_468_006));
    assert_eq!(s, Some(Short { need_mib: SPARE_MIB, free_mib: Some(1433) }));
}

#[test]
fn a_program_the_heap_holds_is_not_short() {
    assert_eq!(short(RUN_HEAP - BESIDE, RUN_HEAP, false, Some(10)), None);
    assert!(short(RUN_HEAP - BESIDE + 1, RUN_HEAP, false, Some(10)).is_some());
}

#[test]
fn the_large_heap_is_never_why() {
    assert_eq!(short(400 * MIB, 288 * MIB, true, Some(0)), None);
}

#[test]
fn the_notice_names_need_and_free() {
    let s = Short { need_mib: 2048, free_mib: Some(1433) };
    let w = words("telegram-desktop", s);
    assert!(w.starts_with("telegram-desktop needs 2048 MiB of free memory to start; "));
    assert!(w.contains("1433 MiB is free"));
    let unknown = words("x", Short { need_mib: 2048, free_mib: None });
    assert!(unknown.contains("free memory is not known"));
}

#[test]
fn a_long_name_is_cut_and_the_words_kept() {
    let s = Short { need_mib: 2048, free_mib: Some(1_048_575) };
    let name = "é".repeat(64);
    let w = words(&name, s);
    assert!(w.len() <= NOTICE_MAX, "{} bytes", w.len());
    assert!(w.ends_with("Close other apps and open it again"));
    assert!(w.contains("1048575 MiB is free"));
}
