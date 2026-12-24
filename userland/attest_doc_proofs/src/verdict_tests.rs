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

//! The sentence over the board: what was proven, what was not, and why.

use nonos_route_proof::RouteVerdict;

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::Signed;
use crate::proofs::judge::verdict::{Tone, Verdict};

const SAID: &str = "The loader says this is proven. Nothing measured the loader.";

fn verdict(f: &Facts, s: &Signed) -> Verdict {
    judged(f, s).verdict
}

#[test]
fn a_whole_boot_names_the_one_thing_it_cannot_show() {
    let v = verdict(&good(), &signed());
    let best = "This machine runs a proven kernel and only release programs.";
    assert_eq!((v.tone, v.title), (Tone::Proven, best));
    assert_eq!(
        v.proven,
        "Checked: the loader, the kernel signature, the rollback check, the STARK proof, the \
         kernel, every program and the TPM document."
    );
    assert_eq!(v.open, "Whether this is the newest release is not shown.");
    // No floor in the TPM keeps the title and says what that means.
    let open =
        Rollback::Checked { keeper: Keeper::Nobody, index: 14, floor: 0, keys: Keys::Release };
    let v = verdict(&Facts { rollback: Some(open), ..good() }, &signed());
    assert_eq!((v.tone, v.title), (Tone::Proven, best));
    assert!(v.open.starts_with("This machine keeps no rollback floor"), "{}", v.open);
    // An older kernel than the floor fails the boot.
    let old = Rollback::Checked { keeper: Keeper::Tpm, index: 13, floor: 14, keys: Keys::Release };
    let v = verdict(&Facts { rollback: Some(old), ..good() }, &signed());
    assert_eq!((v.tone, v.title), (Tone::Failed, "A check failed on this boot."));
}

#[test]
fn a_machine_without_a_tpm_says_whose_word_it_is() {
    let own = Loader::SelfReported { measurement: LOADER, tree: tree([1; 32]) };
    let v = verdict(&Facts { loader: Some(own), ..good() }, &Signed::Refused);
    assert_eq!((v.tone, v.title), (Tone::Open, SAID));
    assert!(v.open.ends_with("no TPM measured what ran."), "{}", v.open);
    // The same with a program that runs on a signature alone, and with no
    // evidence at all; a kernel that did not answer says not even that.
    let list = programs(&[&CLEAN[..], &[P(9, "x", 0x19, Some(255))]].concat());
    for loader in [own, Loader::NoEvidence] {
        let f = Facts { loader: Some(loader), programs: Some(list.clone()), ..good() };
        assert_eq!(verdict(&f, &signed()).title, SAID);
    }
    let silent = verdict(&Facts { loader: None, ..good() }, &signed());
    assert_eq!(silent.title, "This boot is not proven.");
}

#[test]
fn a_kernel_and_programs_that_hold_without_a_document_say_so() {
    let v = verdict(&good(), &Signed::Refused);
    assert_eq!(
        (v.tone, v.title),
        (Tone::Open, "The kernel is proven and every program is in the release.")
    );
}

#[test]
fn a_program_outside_the_release_takes_the_programs_out_of_the_sentence() {
    for p in [P(9, "x", 0x19, Some(255)), P(9, "x", 0x19, Some(3)), P(9, "x", 0, None)] {
        let list = programs(&[&CLEAN[..], &[p]].concat());
        let v = verdict(&Facts { programs: Some(list), ..good() }, &signed());
        assert_eq!(v.title, "The kernel is proven. Not every program is in the release.");
        assert!(!v.proven.contains("program"), "{}", v.proven);
        assert!(v.open.contains("the full set of programs. "), "{}", v.open);
    }
}

#[test]
fn programs_that_could_not_all_be_checked_are_not_called_outsiders() {
    let young = programs_aged(&[&CLEAN[..], &[P(9, "app", 0x19, None)]].concat(), 10);
    for list in [None, Some(Programs { full: true, ..programs(&CLEAN) }), Some(young)] {
        let v = verdict(&Facts { programs: list, ..good() }, &signed());
        assert_eq!(v.title, "The kernel is proven. The programs could not all be checked.");
    }
}

#[test]
fn open_device_memory_brings_the_title_down() {
    let open = Facts { dma: Some(Dma::Open), ..good() };
    let v = verdict(&open, &signed());
    assert_eq!((v.tone, v.title), (Tone::Failed, "Device memory is open on this machine."));
    assert_eq!((v.share.failed, v.share.of), (1, 8));
    let v = verdict(&open, &Signed::Malformed);
    assert_eq!(v.title, "A check failed on this boot.");
    assert!(v.open.starts_with("Failed: the TPM document and device memory."), "{}", v.open);
}

#[test]
fn a_failure_leads_and_names_what_failed() {
    let list = programs(&[P(9, "x", 0x19, None)]);
    let f = Facts { loader: Some(Loader::Refused(1)), programs: Some(list), ..good() };
    let v = verdict(&f, &Signed::Refused);
    assert_eq!((v.tone, v.title), (Tone::Failed, "A check failed on this boot."));
    assert_eq!(v.proven, "Nothing here is proven.");
    assert_eq!(
        v.open,
        "Failed: the loader and a program nobody admitted. The kernel had evidence about its \
         loader and refused it."
    );
}

#[test]
fn one_failure_is_enough_to_say_so() {
    let list = programs(&[&CLEAN[..], &[P(9, "x", 0x19, None)]].concat());
    let failed = [
        (Facts { loader: Some(Loader::Refused(1)), ..good() }, Signed::Refused),
        (Facts { programs: Some(list), ..good() }, signed()),
        (good(), Signed::Failed("the signature")),
        (good(), Signed::Malformed),
    ];
    for (f, s) in failed {
        let v = verdict(&f, &s);
        assert_eq!((v.tone, v.title), (Tone::Failed, "A check failed on this boot."));
        assert!(v.open.starts_with("Failed: "), "{}", v.open);
    }
}

#[test]
fn a_silent_kernel_proves_nothing_and_fails_nothing() {
    let f = Facts { loader: None, record: None, trees: None, programs: None, ..good() };
    let v = verdict(&f, &Signed::Refused);
    assert_eq!((v.tone, v.title), (Tone::Open, "This boot is not proven."));
    assert_eq!(v.proven, "Nothing here is proven.");
}

#[test]
fn a_fact_that_failed_is_named_over_the_board_and_lifts_nothing() {
    let f = Facts { route: RouteVerdict::Exposed, ..good() };
    let v = verdict(&f, &signed());
    assert_eq!(v.tone, Tone::Proven);
    assert!(v.open.ends_with("Needs a look: the network route."), "{}", v.open);
}
