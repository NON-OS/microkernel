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

//! The seal on saved kernel setup, on a real TPM 2.0: the same bytes give
//! the same seal until PCR 7 or PCR 12 moves, whether the owner is empty or
//! sealed, and no session or key stays in the TPM.

use super::floor_release::here;
use super::swtpm::Swtpm;
use super::tools::{held, tool};
use crate::loader_floor::floor_seq::raise_with;
use crate::loader_floor::settings_mac::settings_mac;
use crate::security::tpm::owner::{seal, state};
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the swtpm of the test, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

fn mac(data: &[u8]) -> Option<[u8; 32]> {
    settings_mac(&mut submit, data)
}

fn extend(t: &Swtpm, pcr: u32) {
    tool(Some(t), "tpm2_pcrextend", &[&format!("{pcr}:sha256={}", "5a".repeat(32))]);
}

#[test]
fn the_seal_answers_until_pcr_12_is_extended() {
    let Some(t) = Swtpm::start("the_seal_answers_until_pcr_12_is_extended") else {
        return;
    };
    let before = held(&t);
    let sealed = mac(b"settings").expect("a seal");
    assert_eq!(mac(b"settings"), Some(sealed));
    assert_ne!(mac(b"settingt"), Some(sealed));
    for pcr in [4, 8, 9] {
        extend(&t, pcr);
        assert_eq!(mac(b"settings"), Some(sealed), "a new release keeps them (PCR {pcr})");
    }
    extend(&t, 12);
    assert_ne!(mac(b"settings"), Some(sealed), "the running system cannot seal");
    assert_eq!(held(&t), before, "nothing left in the TPM");
}

#[test]
fn another_secure_boot_policy_gives_another_seal() {
    let Some(t) = Swtpm::start("another_secure_boot_policy_gives_another_seal") else {
        return;
    };
    let sealed = mac(b"settings").expect("a seal");
    extend(&t, 7);
    assert!(mac(b"settings").is_some_and(|m| m != sealed));
}

#[test]
fn settings_saved_before_the_owner_was_sealed_still_open() {
    let Some(t) = Swtpm::start("settings_saved_before_the_owner_was_sealed_still_open") else {
        return;
    };
    let sealed = mac(b"settings").expect("a seal");
    assert!(raise_with(submit, &here(&t), 1));
    seal(true).expect("the owner is sealed");
    assert!(state().expect("state").owner_auth_set);
    let before = held(&t);
    assert_eq!(mac(b"settings"), Some(sealed));
    assert_eq!(held(&t), before);
}
