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

//! No step is about "the disk" alone: from the list to the end every screen
//! shows which one by its name, its size and, until it is done, its serial,
//! and the steps before the write show what it holds. Two frames that
//! differ in one of those alone are different frames.

use install_screen_proofs::install::state::{Screen, State};
use nonos_blk_client::{Contents, Disk, Identity};

use crate::cases::{cases, full_frame};
use crate::shot::Shot;

fn frame(s: &State) -> Shot {
    full_frame(s, 1280, 720, None)
}

/// Whether changing the selected disk by `change` changes what is drawn.
fn shows(make: fn() -> State, change: impl Fn(&mut Disk)) -> bool {
    let before = frame(&make()).px;
    let mut s = make();
    let at = s.selected;
    change(&mut s.disks[at]);
    before != frame(&s).px
}

fn id(d: &mut Disk) -> Option<&mut Identity> {
    d.identity.as_mut()
}

#[test]
fn every_step_names_its_disk() {
    for case in cases() {
        let s = (case.make)();
        let (name, make) = (case.name, case.make);
        let early = matches!(s.screen, Screen::Welcome | Screen::Proofs | Screen::Owner);
        if early || s.selected_disk().is_none_or(|d| d.identity.is_none()) {
            continue;
        }
        assert!(shows(make, |d| id(d).unwrap().model[0] = b'X'), "{name}: no model");
        assert!(shows(make, |d| d.size /= 3), "{name}: no size");
        let serial = shows(make, |d| id(d).unwrap().serial[0] = b'X');
        assert_eq!(serial, s.screen != Screen::Done, "{name}: the serial");
    }
}

#[test]
fn what_is_on_the_disk_is_said_before_it_is_erased() {
    let all = [Contents::Blank, Contents::OtherGpt, Contents::Unknown, Contents::Nonos];
    for name in ["03_disks", "04_erase"] {
        let case = cases().find(|c| c.name == name).expect(name);
        let shots = all.map(|contents| {
            let mut s = (case.make)();
            s.disks[0].contents = contents;
            frame(&s).px
        });
        for i in 0..all.len() {
            for j in 0..i {
                assert!(shots[i] != shots[j], "{name}: {:?} reads as {:?}", all[i], all[j]);
            }
        }
    }
}

/// The writer says NONOS in its reasons, and the screen shows NØNOS, but not
/// in the name of a partition.
#[test]
fn a_reason_names_the_system_as_the_logo_does() {
    let case = cases().find(|c| c.name == "04_erase_refused").expect("it is one");
    let why = |s: &str| frame(&State { prepared: Some(Err(s.into())), ..(case.make)() }).px;
    assert!(why("NONOS needs more") == why("NØNOS needs more"));
    assert!(why("no NONOS-DATA here") != why("no NØNOS-DATA here"));
}
