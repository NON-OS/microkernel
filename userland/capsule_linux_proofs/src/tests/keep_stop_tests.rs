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

//! A run's stops (capsule_linux/src/linux/start.rs, start_stop.rs): each
//! one wipes the home key before the run goes, and a program that stopped
//! on its own has its home saved first.

const START: &str = include_str!("../../../capsule_linux/src/linux/start.rs");
const STOP: &str = include_str!("../../../capsule_linux/src/linux/start_stop.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head} is not there"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").map_or(rest.len(), |n| n + 3)]
}

#[test]
fn a_program_that_stops_has_its_home_saved_then_its_key_wiped() {
    let save = START.find("super::keep::save_now();").expect("saved");
    let end = START.find("super::keep::end();").expect("wiped");
    let gone = START.rfind("super::file::clear_private();").unwrap();
    assert!(save < end && end < gone, "saved, then wiped, then its folders go");
}

#[test]
fn a_run_that_stops_early_wipes_the_key_first() {
    let stop = body(STOP, "pub(super) fn stop(");
    let end = stop.find("super::keep::end();").expect("wiped");
    assert!(end < stop.find("mk_exit(code)").unwrap());
}
