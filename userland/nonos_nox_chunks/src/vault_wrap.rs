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

//! The vault key of a sealed-tests bounty, wrapped to one drawn juror
//! (nox/package/contracts/spec/PROOF-BOUNTY.md, sealed tests): eph_pk[32] |
//! ChaCha20-Poly1305 over the 32-byte vault key, keyed by
//! keccak256(VAULT_WRAP_TAG | X25519 shared | eph_pk | juror_pk), nonce zero,
//! with bountyId | panelId as associated data, so a wrap for another bounty
//! or panel never opens. The ephemeral key is fresh per wrap: no key seals
//! twice. 80 bytes, NoxProofBounty WRAP_LEN.

use nonos_marketplace_abi::Keccak;
use nonos_seal::{open, seal, NONCE_LEN, TAG_LEN};

use crate::answer_types::X25519;

pub const VAULT_WRAP_TAG: &[u8] = b"NONOS.nox.vault.wrap.v1";
pub const WRAP_LEN: usize = 80;

/// The bounty and the panel a wrap is for.
pub type Panel<'a> = (&'a [u8; 32], &'a [u8; 32]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WrapWrong {
    /// Not exactly WRAP_LEN bytes.
    Length,
    /// eph_pk makes an all-zero shared secret.
    LowOrder,
    /// The tag does not verify under the key of this juror for this panel.
    Seal,
}

/// The poster wrap of `vault_key` to `juror_pk`, under a fresh `eph_sk`.
pub fn wrap_vault_key<K: Keccak, X: X25519>(
    (k, x): (&K, &X),
    eph_sk: &[u8; 32],
    juror_pk: &[u8; 32],
    (bounty, panel): Panel<'_>,
    vault_key: &[u8; 32],
) -> Option<[u8; WRAP_LEN]> {
    let (eph_pk, shared) = (x.public(eph_sk), x.dh(eph_sk, juror_pk));
    (!all_zero(&shared)).then_some(())?;
    let key = k.keccak256(&[VAULT_WRAP_TAG, &shared, &eph_pk, juror_pk].concat());
    let mut out = [0u8; WRAP_LEN];
    let (head, body) = out.split_first_chunk_mut::<32>()?;
    *head = eph_pk;
    let ad = [&bounty[..], panel].concat();
    seal(&key, &[0; NONCE_LEN], &ad, vault_key, body).ok()?;
    Some(out)
}

/// The vault key a juror opens with its seal key `juror_sk`.
pub fn open_vault_key<K: Keccak, X: X25519>(
    (k, x): (&K, &X),
    juror_sk: &[u8; 32],
    (bounty, panel): Panel<'_>,
    wrap: &[u8],
) -> Result<[u8; 32], WrapWrong> {
    (wrap.len() == WRAP_LEN).then_some(()).ok_or(WrapWrong::Length)?;
    let (eph_pk, body) = wrap.split_first_chunk::<32>().ok_or(WrapWrong::Length)?;
    (body.len() == 32 + TAG_LEN).then_some(()).ok_or(WrapWrong::Length)?;
    let (juror_pk, shared) = (x.public(juror_sk), x.dh(juror_sk, eph_pk));
    (!all_zero(&shared)).then_some(()).ok_or(WrapWrong::LowOrder)?;
    let key = k.keccak256(&[VAULT_WRAP_TAG, &shared, eph_pk, &juror_pk].concat());
    let mut plain = [0u8; 32];
    let ad = [&bounty[..], panel].concat();
    open(&key, &[0; NONCE_LEN], &ad, body, &mut plain).map_err(|_| WrapWrong::Seal)?;
    Ok(plain)
}

/// Every byte is read, so how long the check takes says nothing about it.
fn all_zero(shared: &[u8; 32]) -> bool {
    shared.iter().fold(0u8, |acc, b| acc | b) == 0
}
