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

//! Who may move the rollback floor (NKA-2026-006). Any program that can send
//! the TPM commands, such as another operating system booted from a stick, is
//! a party without the owner's authorisation. The required property: such a
//! party neither raises the floor nor starts it again.
//!
//! The pair is written only under the release's policy for this PCR 4
//! (nonos-bootloader/src/security/tpm_nv/pair.rs, authorize.rs), so an
//! increment without that policy fails on any TPM. Deleting the pair, and
//! TPM2_Clear, take the owner and the lockout authorisation; the installer
//! sets both to secrets of its own once the floor is in place (step 1 of
//! docs/security/rollback-floor-authorisation.md). Here `tpm2_changeauth`
//! stands in for the installer, with random values the test then forgets.

use super::floor_release::here;
use super::swtpm::Swtpm;
use super::tools::{attempt, hex, tool};
use crate::loader_floor::floor_seq::{floor_with, raise_with};
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the test's own swtpm, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

/// The owner and lockout authorisations set to values nobody keeps.
fn seal(t: &Swtpm) {
    let mut secret = [0u8; 32];
    for hierarchy in ["o", "l"] {
        std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom").expect("urandom"), &mut secret)
            .expect("random");
        tool(Some(t), "tpm2_changeauth", &["-c", hierarchy, &format!("hex:{}", hex(&secret))]);
    }
}

#[test]
fn nobody_without_the_policy_raises_the_floor() {
    let Some(t) = Swtpm::start("nobody_without_the_policy_raises_the_floor") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 1), "release 1 boots");
    for (index, auth) in [("0x01000022", "0x01000022"), ("0x01000022", "o")] {
        assert!(!attempt(&t, "tpm2_nvincrement", &[index, "-C", auth]), "incremented by {auth}");
    }
    assert_eq!(floor_with(submit, &p), Some(1), "the floor stayed where the release left it");
}

#[test]
fn nobody_without_the_policy_rewrites_the_base() {
    let Some(t) = Swtpm::start("nobody_without_the_policy_rewrites_the_base") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 2));
    let base = t.dir.file("base.bin");
    std::fs::write(&base, 0u64.to_be_bytes()).expect("base file");
    for auth in ["0x01000023", "o"] {
        assert!(!attempt(&t, "tpm2_nvwrite", &["0x01000023", "-C", auth, "-i", &base]), "written by {auth}");
    }
    assert_eq!(floor_with(submit, &p), Some(2));
}

#[test]
fn nobody_without_the_owner_starts_the_floor_again() {
    let Some(t) = Swtpm::start("nobody_without_the_owner_starts_the_floor_again") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 3), "release 3 boots");
    seal(&t);
    for index in ["0x01000022", "0x01000023"] {
        assert!(!attempt(&t, "tpm2_nvundefine", &[index, "-C", "o"]), "{index} deleted");
    }
    assert!(!attempt(&t, "tpm2_clear", &["-c", "l"]), "cleared through the lockout hierarchy");
    assert_eq!(floor_with(submit, &p), Some(3), "the floor began again");
}

/// Before the installer seals the owner, anyone may delete the pair: the
/// window step 2's shadow closes (floor_shadow_tests.rs).
#[test]
fn an_unsealed_owner_leaves_the_pair_deletable() {
    let Some(t) = Swtpm::start("an_unsealed_owner_leaves_the_pair_deletable") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 3));
    assert!(attempt(&t, "tpm2_nvundefine", &["0x01000023", "-C", "o"]), "the empty owner password deletes");
}
