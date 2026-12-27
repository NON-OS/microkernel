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

//! Opening a kept record (`capsule_keyring/src/vault/either.rs`), over a
//! TPM that gives each root, or refuses it with an errno the test sets.

#[path = "../../../capsule_keyring/src/vault/either.rs"]
mod either;
#[path = "../../../capsule_keyring/src/vault/error.rs"]
mod error;
mod root;
#[path = "../../../capsule_keyring/src/vault/wipe.rs"]
mod wipe;

use nonos_libc::{MACHINE_KEY_NO_TPM, MACHINE_KEY_WRONG_STATE};

use either::{open_either, Sealed};
use error::VaultError;
use root::{answers, BOUND, LEGACY};

const RECORD: &[u8] = b"keyring.lock.verifier";
const PLAIN: [u8; 32] = [0x42; 32];
const TIMEOUT: i64 = -110;
const IO: i64 = -5;

fn sealed_under(root: [u8; 32]) -> Vec<u8> {
    let mut out = vec![0u8; PLAIN.len() + nonos_vault::OVERHEAD];
    let n = nonos_vault::seal(&root, RECORD, &PLAIN, &[3; 12], &mut out).unwrap();
    out.truncate(n);
    out
}

fn open(bytes: &[u8]) -> Result<Sealed, VaultError> {
    let mut out = [0u8; 32];
    let opened = open_either(RECORD, bytes, &mut out);
    assert_eq!(out, if opened.is_ok() { PLAIN } else { [0; 32] }, "nothing is left of a failure");
    opened.map(|(_, sealed)| sealed)
}

#[test]
fn each_root_opens_what_it_sealed() {
    answers(Ok(BOUND), Ok(LEGACY));
    assert_eq!(open(&sealed_under(BOUND)), Ok(Sealed::Bound));
    assert_eq!(open(&sealed_under(LEGACY)), Ok(Sealed::Legacy));
    assert_eq!(open(&sealed_under([9; 32])), Err(VaultError::Tampered));
}

#[test]
fn a_tpm_that_did_not_answer_says_nothing_of_the_record() {
    let kept = sealed_under(BOUND);
    for rc in [TIMEOUT, IO] {
        answers(Err(rc), Err(rc));
        assert_eq!(open(&kept), Err(VaultError::NotNow));
        answers(Err(rc), Ok(LEGACY));
        assert_eq!(open(&kept), Err(VaultError::NotNow), "the legacy root says nothing of it");
        answers(Ok(BOUND), Err(rc));
        assert_eq!(open(&sealed_under(LEGACY)), Err(VaultError::NotNow));
        assert_eq!(open(&kept), Ok(Sealed::Bound));
    }
}

#[test]
fn no_tpm_and_another_boot_state_are_final() {
    for rc in [MACHINE_KEY_NO_TPM, MACHINE_KEY_WRONG_STATE] {
        answers(Err(rc), Err(rc));
        assert_eq!(open(&sealed_under(BOUND)), Err(VaultError::NoKey));
    }
}
