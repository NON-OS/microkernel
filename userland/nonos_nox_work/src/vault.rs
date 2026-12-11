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

//! The test vault of a bounty (nox/package/contracts/spec/JURY-EVIDENCE.md): the
//! the archive of the poster under ChaCha20-Poly1305 with a fresh vaultKey and a zero
//! nonce, vaultHash the SHA-256 of the ciphertext, and vaultCommit =
//! keccak256(abi.encode(VAULT_TAG, bountyId, vaultHash, vaultKey)). A juror
//! opens the archive only after checking the ciphertext against vaultHash
//! and the key and hash against the commitment the bounty holds.

use alloc::vec;
use alloc::vec::Vec;

use nonos_hash::sha256;
use nonos_marketplace_abi::Keccak;
use nonos_nox_config::VAULT_TAG;
use nonos_seal::{open, seal, NONCE_LEN, TAG_LEN};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VaultWrong {
    /// The SHA-256 of the ciphertext is not the vaultHash given with it.
    HashDiffers,
    /// That hash and key are not what the bounty committed to.
    NotCommitted,
    /// The tag does not verify under the key.
    Seal,
}

/// A sealed vault: the ciphertext the poster serves, its hash, and the
/// commitment `post` or `postSealed` records.
pub struct Vault {
    pub ciphertext: Vec<u8>,
    pub hash: [u8; 32],
    pub commit: [u8; 32],
}

pub fn vault_commit(
    k: &impl Keccak,
    bounty: &[u8; 32],
    hash: &[u8; 32],
    key: &[u8; 32],
) -> [u8; 32] {
    k.keccak256(&[&VAULT_TAG[..], bounty, hash, key].concat())
}

/// The poster vault of `archive` under a fresh `key`, used for this
/// vault only.
pub fn seal_vault(
    k: &impl Keccak,
    bounty: &[u8; 32],
    key: &[u8; 32],
    archive: &[u8],
) -> Option<Vault> {
    let mut ciphertext = vec![0u8; archive.len().checked_add(TAG_LEN)?];
    seal(key, &[0; NONCE_LEN], &[], archive, &mut ciphertext).ok()?;
    let hash = sha256(&ciphertext);
    let commit = vault_commit(k, bounty, &hash, key);
    Some(Vault { ciphertext, hash, commit })
}

/// The archive, once the ciphertext, its hash and the key all agree with
/// the bounty `commit`.
pub fn open_vault(
    k: &impl Keccak,
    (bounty, commit): (&[u8; 32], &[u8; 32]),
    (hash, key): (&[u8; 32], &[u8; 32]),
    ciphertext: &[u8],
) -> Result<Vec<u8>, VaultWrong> {
    (sha256(ciphertext) == *hash).then_some(()).ok_or(VaultWrong::HashDiffers)?;
    (vault_commit(k, bounty, hash, key) == *commit)
        .then_some(())
        .ok_or(VaultWrong::NotCommitted)?;
    let len = ciphertext.len().checked_sub(TAG_LEN).ok_or(VaultWrong::Seal)?;
    let mut archive = vec![0u8; len];
    open(key, &[0; NONCE_LEN], &[], ciphertext, &mut archive).map_err(|_| VaultWrong::Seal)?;
    Ok(archive)
}
