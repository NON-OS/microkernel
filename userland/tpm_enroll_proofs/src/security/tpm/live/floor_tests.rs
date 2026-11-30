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

//! The loader's rollback floor on a real TPM 2.0, in the protected pair
//! (NKA-2026-006): defined under the owner, written only under the release's
//! policy for this PCR 4, and used only when its public area is the loader's
//! own. The spec's step 1 tests, beside the authorisation ones in
//! floor_authorisation_tests.rs.

use super::dir::Dir;
use super::floor_release::{here, pcr4, policy};
use super::swtpm::Swtpm;
use super::tools::{attempt, hex, tool};
use crate::loader_floor::floor_seq::{floor_and_base_with, floor_with, raise_with};
use crate::loader_floor::pair::{counter_public, define};
use crate::loader_floor::policy_digest::auth_policy;
use crate::security::tpm::boot_reads::rollback_floor;
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the test's own swtpm, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

#[test]
fn a_new_tpm_starts_the_floor_at_zero_and_the_policy_raises_it() {
    let Some(t) = Swtpm::start("a_new_tpm_starts_the_floor_at_zero_and_the_policy_raises_it") else {
        return;
    };
    let p = here(&t);
    assert_eq!(floor_and_base_with(submit, &p), Some((0, true)), "a new TPM, its base set now");
    assert!(raise_with(submit, &p, 5), "a kernel at index 5 verified");
    assert_eq!(floor_and_base_with(submit, &p), Some((5, false)));
    let text = String::from_utf8_lossy(&tool(Some(&t), "tpm2_nvreadpublic", &["0x01000023"])).into_owned();
    assert!(text.contains("writelocked"), "the base takes no write once set: {text}");
    // The kernel's read of the new pair gives the floor the loader left.
    assert_eq!(rollback_floor().ok(), Some(5), "the verdict's floor is the loader's");
}

#[test]
fn an_increment_or_a_base_write_from_another_pcr_4_is_refused() {
    let Some(t) = Swtpm::start("an_increment_or_a_base_write_from_another_pcr_4_is_refused") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 2));
    tool(Some(&t), "tpm2_pcrextend", &["4:sha256=0000000000000000000000000000000000000000000000000000000000000001"]);
    assert!(!raise_with(submit, &p, 5), "another loader's PCR 4 is not approved");
    assert_eq!(floor_with(submit, &p), Some(2), "the floor did not move, and still reads");
    // With approvals for the new PCR 4 the same release key's policy holds again.
    assert!(raise_with(submit, &policy(7, &[pcr4(&t)]), 5));
    assert_eq!(floor_with(submit, &p), Some(5));
}

#[test]
fn a_fresh_pair_on_a_tpm_whose_pcr_4_is_not_approved_stays_unwritten() {
    let Some(t) = Swtpm::start("a_fresh_pair_on_a_tpm_whose_pcr_4_is_not_approved_stays_unwritten") else {
        return;
    };
    let other = policy(7, &[[0xEE; 32]]);
    assert_eq!(floor_with(submit, &other), None, "the counter cannot be started");
    assert!(!attempt(&t, "tpm2_nvincrement", &["0x01000022", "-C", "0x01000022"]), "nor by its authValue");
    assert_eq!(floor_and_base_with(submit, &here(&t)), Some((0, true)), "the approved loader starts it");
}

fn squat(t: &Swtpm, dir: &Dir, attrs: &str, auth_policy: Option<&[u8; 32]>, size: &str) {
    let mut args = vec!["0x01000022", "-C", "o", "-s", size, "-a", attrs];
    let file = dir.file("policy.bin");
    if let Some(digest) = auth_policy {
        std::fs::write(&file, digest).expect("policy file");
        args.extend_from_slice(&["-L", file.as_str()]);
    }
    tool(Some(t), "tpm2_nvdefine", &args);
}

#[test]
fn a_counter_squatted_under_another_name_is_refused() {
    for (attrs, other_policy, size) in [
        ("nt=counter|authwrite|authread|no_da", false, "8"),
        ("nt=counter|policywrite|authread|no_da", true, "8"),
    ] {
        let Some(t) = Swtpm::start("a_counter_squatted_under_another_name_is_refused") else {
            return;
        };
        let p = here(&t);
        let dir = Dir::new();
        let other = auth_policy(&policy(9, &[]).key_name());
        squat(&t, &dir, attrs, other_policy.then_some(&other), size);
        assert_eq!(floor_with(submit, &p), None, "{attrs}: not the loader's index");
        assert!(!raise_with(submit, &p, 1), "{attrs}: and nothing is raised through it");
    }
}

#[test]
fn a_counter_defined_first_with_the_loaders_name_is_adopted() {
    let Some(t) = Swtpm::start("a_counter_defined_first_with_the_loaders_name_is_adopted") else {
        return;
    };
    let p = here(&t);
    let dir = Dir::new();
    let auth = auth_policy(&p.key_name());
    squat(&t, &dir, "nt=counter|policywrite|authread|no_da", Some(&auth), "8");
    let text = String::from_utf8_lossy(&tool(Some(&t), "tpm2_nvreadpublic", &["0x01000022"])).into_owned();
    assert!(text.to_lowercase().contains(&hex(&auth)), "defined with the loader's authPolicy: {text}");
    assert_eq!(floor_and_base_with(submit, &p), Some((0, true)), "adopted: the floor starts as on a new TPM");
    assert!(raise_with(submit, &p, 3));
    assert_eq!(floor_with(submit, &p), Some(3));
}

#[test]
fn the_old_pairs_floor_is_carried_to_the_protected_pair() {
    let Some(t) = Swtpm::start("the_old_pairs_floor_is_carried_to_the_protected_pair") else {
        return;
    };
    let dir = Dir::new();
    // The old pair as the old loader left it: counter and base, floor 3.
    tool(Some(&t), "tpm2_nvdefine", &["0x01000020", "-C", "o", "-s", "8", "-a", "authread|authwrite|nt=counter|no_da"]);
    for _ in 0..7 {
        tool(Some(&t), "tpm2_nvincrement", &["0x01000020", "-C", "0x01000020"]);
    }
    let raw = tool(Some(&t), "tpm2_nvread", &["0x01000020", "-C", "0x01000020", "-s", "8"]);
    let counter = u64::from_be_bytes(raw[..8].try_into().expect("8 bytes"));
    tool(Some(&t), "tpm2_nvdefine", &["0x01000021", "-C", "o", "-s", "8", "-a", "authread|authwrite|no_da"]);
    let base = dir.file("base.bin");
    std::fs::write(&base, (counter - 3).to_be_bytes()).expect("base file");
    tool(Some(&t), "tpm2_nvwrite", &["0x01000021", "-C", "0x01000021", "-i", base.as_str()]);
    let p = here(&t);
    assert_eq!(floor_and_base_with(submit, &p), Some((3, true)), "carried across");
    assert_eq!(floor_and_base_with(submit, &p), Some((3, false)), "and held, read from the new pair");
    assert_eq!(rollback_floor().ok(), Some(3));
}

/// The machine that refused every release: the old loader's self-test counted
/// every boot on the legacy counter 0x01000010, so the TPM's counters stood
/// high, and the TPM starts every new counter above that, through TPM2_Clear.
/// The floor is the counter's rise over its base, so it begins at 0 there.
#[test]
fn a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear() {
    let Some(t) = Swtpm::start("a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear") else {
        return;
    };
    let legacy = ["0x01000010"];
    tool(Some(&t), "tpm2_nvdefine", &[legacy[0], "-C", "o", "-s", "8", "-a", "authread|authwrite|nt=counter|no_da"]);
    for _ in 0..40 {
        tool(Some(&t), "tpm2_nvincrement", &[legacy[0], "-C", legacy[0]]);
    }
    tool(Some(&t), "tpm2_clear", &["-c", "p"]);
    let p = here(&t);
    assert_eq!(floor_and_base_with(submit, &p), Some((0, true)), "the counter starts above 40; the floor at 0");
    assert!(raise_with(submit, &p, 1), "release 1 boots");
    assert_eq!(floor_with(submit, &p), Some(1));
}

/// The audit's own remedy, POLICY_DELETE on an owner index, is refused: an
/// index the owner defines cannot carry it, so the pair is held by the owner
/// and lockout authorisations instead.
#[test]
fn an_owner_counter_cannot_carry_policy_delete() {
    let Some(t) = Swtpm::start("an_owner_counter_cannot_carry_policy_delete") else {
        return;
    };
    let p = here(&t);
    let mut public = counter_public(&auth_policy(&p.key_name()));
    let attrs = u32::from_be_bytes(public[6..10].try_into().expect("attributes")) | 0x400;
    public[6..10].copy_from_slice(&attrs.to_be_bytes());
    let mut out = [0u8; 64];
    assert!(submit(&define(&public), &mut out).is_some_and(|n| n >= 10));
    let rc = u32::from_be_bytes([out[6], out[7], out[8], out[9]]);
    assert_eq!(rc, 0x2C2, "TPM_RC_ATTRIBUTES on publicInfo");
}
