// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Removing NØNOS, given up or stopped: what was asked of one disk is not
//! asked of the next, and a disk no write was sent to is not said to have
//! lost anything.

use install_screen_proofs::install::job::removal::stopped;
use install_screen_proofs::install::state::{Choice, Screen, State};
use install_screen_proofs::install::survey::listed;
use install_screen_proofs::install::ui::screens::done::said;
use install_screen_proofs::install::ui::steps::steps;
use install_screen_proofs::install::ui::subtitle::subtitle;
use nonos_app_skeleton::KEY_ESC;
use nonos_blk_client::{Contents, Survey};
use nonos_disk::{RemoveError, SinkError};

use crate::again::{case, press};
use crate::cases::full_frame;
use crate::machine::disks;

const INSTALL: [&str; 3] = ["Erase", "Write and check", "Installed"];

fn asks(s: &State) -> Vec<&'static str> {
    let names = steps(s).0;
    names[names.len() - 3..].to_vec()
}

/// X on a disk, then Escape: the list is the one before X.
#[test]
fn a_removal_given_up_leaves_the_rail_of_an_install() {
    let mut s = case("06_remove");
    assert_eq!(asks(&s), ["Remove", "Clear", "Removed"]);
    press(&mut s, KEY_ESC);
    assert!(s.screen == Screen::Disks && s.choice == Choice::Erase);
    assert_eq!(asks(&s), INSTALL);
    let before = State { screen: Screen::Disks, choice: Choice::Erase, ..case("06_remove") };
    let [after, before] = [&s, &before].map(|s| full_frame(s, 1280, 720, None).px);
    assert!(after == before);
}

/// A new list after a removal stopped, and after an update did.
#[test]
fn a_new_list_asks_nothing_of_the_disk_before() {
    for name in ["11_stopped_remove", "11_stopped_update"] {
        let mut s = State { selected: 0, ..case(name) };
        listed(&mut s, Survey { disks: disks(Contents::Nonos), raid: false });
        assert!(s.choice == Choice::Erase && s.removal.is_none() && s.keep.is_none(), "{name}");
        s.screen = Screen::Disks;
        assert_eq!(asks(&s), INSTALL, "{name}");
    }
}

#[test]
fn only_a_refused_write_was_sent() {
    let sent = |e| stopped(e, 0).sent;
    assert!(!sent(RemoveError::Unread) && !sent(RemoveError::NotNonos));
    assert!(sent(RemoveError::Sink(SinkError(-5))));
    let o = stopped(RemoveError::NotNonos, 0);
    assert_eq!(o.error, Some(RemoveError::NotNonos.to_string()));
}

/// Nothing under the title says more than that it stopped.
#[test]
fn the_stopped_screen_says_what_stopped() {
    let line = |name| subtitle(&case(name));
    assert_eq!(line("11_stopped_remove"), "The removal stopped.");
    assert_eq!(line("11_stopped_remove_before"), "The removal stopped.");
    assert_eq!(line("11_stopped_update"), "The update stopped.");
    assert_eq!(line("11_stopped_swapped_before"), "The install stopped.");
    assert_eq!(line("11_stopped_early"), "The install stopped.");
    assert_eq!(line("01_welcome_no_image"), "This boot cannot install NØNOS.");
}

/// A removal clears both partition tables, and its last screen says so.
#[test]
fn the_removed_screen_says_the_disk_has_no_table_left() {
    let [done, _, next] = said(true, false);
    assert!(done.contains("partition table") && !done.contains("as it was"), "{done}");
    assert!(next.contains("another system"), "{next}");
    assert_eq!(said(true, true), said(true, false), "a removal, whatever else");
    assert_ne!(said(false, false), said(true, false));
}

/// A fresh install promises no start it cannot make: the installer writes no
/// firmware boot entry, so the screen says what to do when the firmware does
/// not try the disk, and that NØNOS makes its entry once it runs from it.
#[test]
fn a_fresh_install_says_what_to_do_if_the_disk_does_not_start() {
    let [_, now, next] = said(false, false);
    assert!(now.contains("Remove the USB stick"), "{now}");
    assert!(next.contains("boot menu") && next.contains("choose this disk"), "{next}");
    assert!(!next.contains("from now on"), "the install promises a start: {next}");
}
