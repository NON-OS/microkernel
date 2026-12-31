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

//! A program made in a box runs in that box only in a run of a toolchain
//! image that reaches nothing outside it (app/made_here.rs), and the proof
//! is waived nowhere else (attest.rs).

use nonos_linux_policy::mask::{
    EXEC, FILES_HOME, FILES_USER, JIT, MODELS_RO, NET_ANON, NET_LISTEN_LO, SERVE_ONE, TTY, WAYLAND,
};

use crate::home_listings::{BUILDS, MONERO, MONERO_PROGRAM, TELEGRAM_IMAGE};
use crate::made_here::runs_what_it_makes;

/// The box the toolchain images are published with.
const BOX: u64 = FILES_HOME | EXEC | TTY;

#[test]
fn each_toolchain_image_runs_what_it_makes() {
    for (listing, program) in BUILDS {
        assert!(runs_what_it_makes(listing, program, BOX, false));
        assert!(runs_what_it_makes(listing, program, BOX | JIT, false));
        assert!(runs_what_it_makes(listing, &[7; 32], BOX, false), "a newer release of it");
        assert!(runs_what_it_makes(&[7; 32], program, BOX, false), "a catalogue of other keys");
    }
}

#[test]
fn no_other_listing_does() {
    for (listing, program) in [
        (MONERO, MONERO_PROGRAM),
        (TELEGRAM_IMAGE, [7; 32]),
        ([7; 32], [8; 32]),
        ([0; 32], [0; 32]),
    ] {
        assert!(!runs_what_it_makes(&listing, &program, BOX, false));
    }
}

#[test]
fn a_compiler_no_listing_names_does_not() {
    for (_, program) in BUILDS {
        assert!(!runs_what_it_makes(&[0; 32], program, BOX, false));
    }
}

#[test]
fn a_box_that_reaches_anything_outside_it_does_not() {
    let (listing, program) = &BUILDS[0];
    for bit in [NET_ANON, NET_LISTEN_LO, FILES_USER, MODELS_RO, WAYLAND, SERVE_ONE] {
        assert!(!runs_what_it_makes(listing, program, BOX | bit, false), "{bit:#x}");
    }
}

#[test]
fn a_run_with_no_home_or_no_exec_or_in_a_box_of_its_own_does_not() {
    let (listing, program) = &BUILDS[0];
    assert!(!runs_what_it_makes(listing, program, BOX & !FILES_HOME, false));
    assert!(!runs_what_it_makes(listing, program, BOX & !EXEC, false));
    assert!(!runs_what_it_makes(listing, program, BOX, true));
}

const ATTEST: &str = include_str!("../../../capsule_linux/src/linux/attest.rs");
const FAMILY: &str = include_str!("../../../capsule_linux/src/linux/app/family.rs");
const START: &str = include_str!("../../../capsule_linux/src/linux/start_guest.rs");
const WITHIN: &str = include_str!("../../../capsule_linux/src/linux/terminal_launch/within.rs");

#[test]
fn the_proof_is_waived_only_by_that_rule_and_only_in_the_family_folders() {
    assert_eq!(ATTEST.matches("CapsuleVerifySummary::zeroed()").count(), 1);
    assert!(ATTEST.contains("if crate::linux::app::made_here(path) {"));
    assert!(
        FAMILY.contains("MAKES.load(Ordering::Relaxed) && crate::linux::file::is_private(path)")
    );
    assert_eq!(FAMILY.matches("MAKES.store(").count(), 1, "decided once, as the family starts");
}

#[test]
fn a_program_named_in_an_image_starts_after_the_image_is_proved_and_its_home_open() {
    let at = |needle: &str| START.find(needle).unwrap_or_else(|| panic!("{needle}"));
    let proved = at("guest.app = match prove(path, bytes, &launch.origin)");
    let boxed = at("guest.app = super::boxed::narrow(guest.app);");
    let home = at("super::start_home::open(guest, key)?;");
    let named = at("within::step_in(guest, named)?");
    assert!(proved < boxed && boxed < home && home < named);
    assert!(named < at("mk_foreign_start("));
    let narrows = "guest.app = guest.app.exec(&crate::linux::boxed::exec_program(app));";
    assert!(WITHIN.contains(narrows), "never wider than the box of the image");
}
