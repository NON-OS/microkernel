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

//! The table write window: CR0 inside it differs from CR0 outside only in
//! WP, interrupts come back on only where they were on, and the kernel's
//! window turns interrupts off before CR0 changes, keeps the store between
//! the two CR0 writes with no `nomem` asm, and puts back the CR0 it read.

use super::table_window::{opened, reenables};

const WINDOW: &str = include_str!("../../../../../src/memory/paging/table_window.rs");
const WP: u64 = 1 << 16;

#[test]
fn the_window_clears_write_protection_and_nothing_else() {
    for cr0 in [0x8005_0033u64, 0x8001_0011, WP, u64::MAX, 0] {
        assert_eq!(opened(cr0), cr0 & !WP, "{cr0:#x}");
        assert_eq!(opened(cr0) | (cr0 & WP), cr0, "{cr0:#x}");
    }
}

#[test]
fn interrupts_come_back_only_where_they_were_on() {
    assert!(reenables(0x202));
    assert!(!reenables(0x002));
    assert!(!reenables(!(1u64 << 9)));
}

#[test]
fn the_store_sits_inside_the_window_in_order() {
    let body = &WINDOW[WINDOW.find("pub fn write(").expect("the window")..];
    let at = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s}"));
    let cli = at("\"cli\"");
    let open = at("in(reg) opened(cr0)");
    let store = at("write_volatile(slot, value)");
    let close = at("in(reg) cr0,");
    let sti = at("\"sti\"");
    assert!(cli < open && open < store && store < close && close < sti);
    assert!(!body.contains("nomem"), "an asm the store could move across");
}

#[test]
fn a_whole_table_is_written_inside_one_window_in_order() {
    let body = &WINDOW[WINDOW.find("pub fn write_all(").expect("write_all")..];
    let at = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s}"));
    let (cli, open) = (at("\"cli\""), at("in(reg) opened(cr0)"));
    let (store, close, sti) =
        (at("write_volatile(slot, value)"), at("in(reg) cr0,"), at("\"sti\""));
    assert!(cli < open && open < store && store < close && close < sti);
    assert!(at("for slot in table.iter_mut()") < store && !body.contains("nomem"));
}
