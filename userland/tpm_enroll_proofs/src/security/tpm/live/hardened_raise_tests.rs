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

//! Hardened on a real TPM 2.0 when the floor is not raised (NKA-2026-006).
//! The loader asks raise_rule what to do with the TPM's own answer: a boot
//! path no approval covers holds the floor and boots, and a raise the TPM
//! refused although an approval covers this PCR 4 stops the boot.

use super::dir::Dir;
use super::floor_release::{here, pcr4, policy};
use super::swtpm::Swtpm;
use super::tools::tool;
use crate::loader_floor::floor_seq::{floor_with, raise_with};
use crate::loader_floor::policy_digest::auth_policy;
use crate::loader_floor::raise_rule::{raise_rule, Raise};
use crate::security::tpm::transact;

/// SecurityMode::Hardened.requires_tpm() (nonos-bootloader/src/menu/types/mode.rs:57),
/// which boot_proofs' raise_rule_tests run for every profile.
const HARDENED_REQUIRES_TPM: bool = true;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the test's own swtpm, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

#[test]
fn hardened_holds_the_floor_and_boots_on_a_boot_path_no_approval_covers() {
    let Some(t) = Swtpm::start("hardened_holds_the_floor_and_boots_on_an_unapproved_path") else {
        return;
    };
    let release = here(&t);
    assert!(raise_with(submit, &release, 1), "release 1 on the approved path");

    tool(Some(&t), "tpm2_pcrextend", &["4:sha256=0000000000000000000000000000000000000000000000000000000000000009"]);
    let covered = release.approvals.cover(&pcr4(&t));
    assert!(!covered, "firmware tried another option first: no approval covers this PCR 4");
    let raised = raise_with(submit, &release, 2);
    assert!(!raised, "the TPM refuses the raise");
    assert_eq!(raise_rule(raised, covered, true, HARDENED_REQUIRES_TPM), Raise::HeldUnapproved, "Hardened boots");
    assert_eq!(floor_with(submit, &release), Some(1), "the floor is held");
}

#[test]
fn hardened_stops_when_the_tpm_refuses_an_approved_raise() {
    let Some(t) = Swtpm::start("hardened_stops_when_the_tpm_refuses_an_approved_raise") else {
        return;
    };
    let release = here(&t);
    let covered = release.approvals.cover(&pcr4(&t));
    assert!(covered, "an approval covers this PCR 4");

    /* Someone defined the counter first under a policy of their own. */
    let dir = Dir::new();
    let file = dir.file("policy.bin");
    std::fs::write(&file, auth_policy(&policy(9, &[]).key_name())).expect("policy file");
    tool(
        Some(&t),
        "tpm2_nvdefine",
        &["0x01000022", "-C", "o", "-s", "8", "-a", "nt=counter|policywrite|authread|no_da", "-L", file.as_str()],
    );
    let raised = raise_with(submit, &release, 1);
    assert!(!raised, "the TPM refuses the raise through a pair that is not the loader's");
    assert_eq!(raise_rule(raised, covered, true, HARDENED_REQUIRES_TPM), Raise::Stop, "Hardened stops");
}
