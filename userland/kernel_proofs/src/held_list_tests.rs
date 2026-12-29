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
//! An app held until it is first opened stays held while its start fails
//! for want of memory, so the next open asks again under its own name, and
//! is held no more once a start runs it.

use crate::proofs::proofs_4::held_list::HeldList;

const HELD: &str = include_str!("../../../src/userspace/init/spawn_plan/held.rs");

#[test]
fn a_start_that_failed_leaves_the_app_held_for_the_next_open() {
    let mut list: HeldList<u8> = HeldList::new();
    list.hold("app_settings", 7);
    list.hold("app_terminal", 9);
    assert_eq!(list.find("app_settings"), Some(7));
    list.started("app_settings", 0);
    assert_eq!(list.find("app_settings"), Some(7), "refused: asked again on the next open");
    list.started("app_settings", 0);
    assert_eq!(list.find("app_settings"), Some(7), "and again");
    list.started("app_settings", 81);
    assert_eq!(list.find("app_settings"), None, "running: held no more");
    assert_eq!(list.find("app_terminal"), Some(9), "another app stays held");
    assert_eq!(list.find("app_clock"), None);
}

#[test]
fn an_app_is_held_once() {
    let mut list: HeldList<u8> = HeldList::new();
    list.hold("app_about", 1);
    list.hold("app_about", 2);
    assert_eq!(list.find("app_about"), Some(1));
    list.started("app_about", 5);
    assert_eq!(list.find("app_about"), None, "no copy left behind");
}

#[test]
fn the_start_reads_the_held_app_and_tells_the_list_how_it_went() {
    let at = HELD.find("fn start_held").expect("the start");
    let body = &HELD[at..];
    let find = body.find("HELD.lock().find(name)?").expect("read, left held");
    let boot = body.find("capsule_boot::boot(").expect("the boot spawn");
    let told = body.find("HELD.lock().started(name, pid)").expect("the outcome told");
    assert!(find < boot && boot < told);
    assert!(
        !body.contains("swap_remove") && !body.contains(".remove("),
        "never taken before it runs"
    );
}
