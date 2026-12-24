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

//! A listing whose install finished and whose stage then gave way to make
//! room still reads as installed (installed.rs). Before, after the 33rd
//! install of a boot, the store read it as never asked for and offered
//! Install instead of Open.

use super::installed::{Installed, KEPT};

const STATUS: &str = include_str!("../../../../src/userspace/init/linux_jobs/status.rs");

#[test]
fn an_install_that_gave_way_is_still_installed_until_asked_again() {
    let mut i = Installed::new();
    assert!(!i.holds("linux.htop"));
    i.remember("linux.htop");
    assert!(i.holds("linux.htop"));
    i.forget("linux.htop");
    assert!(!i.holds("linux.htop"), "a new request is read from its stage");
}

#[test]
fn the_set_keeps_the_newest_when_full() {
    let mut i = Installed::new();
    for n in 0..KEPT + 10 {
        i.remember(&format!("linux.p{n}"));
    }
    assert!(!i.holds("linux.p0"), "the oldest let go");
    assert!(i.holds(&format!("linux.p{}", KEPT + 9)));
}

#[test]
fn a_listing_remembered_again_takes_one_place_not_two() {
    let mut i = Installed::new();
    for n in 0..KEPT - 1 {
        i.remember(&format!("linux.p{n}"));
    }
    i.remember("linux.again");
    i.remember("linux.again");
    i.remember("linux.last");
    assert!(!i.holds("linux.p0"), "one place made for the last");
    assert!(i.holds("linux.p1"), "not two: the second remember took no place");
}

#[test]
fn the_table_remembers_what_gave_way_and_reads_it_back() {
    let room = STATUS.find("fn room(").expect("room");
    let gave =
        STATUS[room..].find("t.installed.remember(&oldest)").expect("an evicted install") + room;
    assert!(STATUS[room..gave].contains("Stage::Installed"), "only an install, not a failure");
    let get = STATUS.find("pub(crate) fn get(").expect("get");
    assert!(STATUS[get..].contains("t.installed.holds(listing).then_some(Stage::Installed)"));
    let set = STATUS.find("pub(crate) fn set(").expect("set");
    let next = STATUS[set..].find("\npub(crate) fn").unwrap() + set;
    assert!(STATUS[set..next].contains("t.installed.forget(listing)"));
}
