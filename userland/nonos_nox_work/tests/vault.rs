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

//! The test vault of a bounty opens for a juror only when the ciphertext, its
//! hash and the key all agree with the commitment the bounty holds; a
//! poster who commits to a vault that does not open is caught as a seal
//! that does not open.

mod host;

use host::Host;
use nonos_nox_work::{open_vault, seal_vault, vault_commit, VaultWrong};

const BOUNTY: [u8; 32] = [0x99; 32];
const KEY: [u8; 32] = [0x66; 32];
const ARCHIVE: &[u8] = b"nonos-taskgraph 1\nseal tests/a.rs 00\n";

fn open(
    commit: &[u8; 32],
    hash: &[u8; 32],
    key: &[u8; 32],
    ct: &[u8],
) -> Result<Vec<u8>, VaultWrong> {
    open_vault(&Host, (&BOUNTY, commit), (hash, key), ct)
}

#[test]
fn a_vault_opens_to_its_archive_under_its_commitment() {
    let v = seal_vault(&Host, &BOUNTY, &KEY, ARCHIVE).unwrap();
    assert_eq!(v.ciphertext.len(), ARCHIVE.len() + 16);
    assert_eq!(v.commit, vault_commit(&Host, &BOUNTY, &v.hash, &KEY));
    assert_eq!(open(&v.commit, &v.hash, &KEY, &v.ciphertext).unwrap(), ARCHIVE);
}

#[test]
fn nothing_but_the_committed_vault_opens() {
    let v = seal_vault(&Host, &BOUNTY, &KEY, ARCHIVE).unwrap();
    let mut bent = v.ciphertext.clone();
    bent[0] ^= 1;
    assert_eq!(open(&v.commit, &v.hash, &KEY, &bent), Err(VaultWrong::HashDiffers));
    assert_eq!(open(&v.commit, &v.hash, &[0x67; 32], &v.ciphertext), Err(VaultWrong::NotCommitted));
    let other = vault_commit(&Host, &[0x98; 32], &v.hash, &KEY);
    assert_eq!(
        open(&other, &v.hash, &KEY, &v.ciphertext),
        Err(VaultWrong::NotCommitted),
        "another bounty"
    );
}

/// A poster can commit honestly to bytes that are not a vault under the
/// key. The juror then cannot open it, and votes that the seal did not open.
#[test]
fn a_committed_vault_that_does_not_open_is_a_failed_seal() {
    let garbage = vec![0x42u8; 64];
    let hash = nonos_hash::sha256(&garbage);
    let commit = vault_commit(&Host, &BOUNTY, &hash, &KEY);
    assert_eq!(open(&commit, &hash, &KEY, &garbage), Err(VaultWrong::Seal));
    let short = vec![0x42u8; 15];
    let hash = nonos_hash::sha256(&short);
    let commit = vault_commit(&Host, &BOUNTY, &hash, &KEY);
    assert_eq!(open(&commit, &hash, &KEY, &short), Err(VaultWrong::Seal));
}
