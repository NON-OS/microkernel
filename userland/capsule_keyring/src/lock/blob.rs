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

//! The record to and from the blob the shell keeps. Sealed under the
//! machine key wherever the TPM gives one; plain only on a machine with no
//! TPM, and a plain blob is taken back only there, so a record written in
//! the clear cannot stand in for a sealed one. A sealed blob carries the
//! sealed master of the kept homes after the record (home/), so the shell's
//! one write keeps the record and the master that goes with it.

use alloc::vec::Vec;

use nonos_libc::{machine_key, MACHINE_KEY_NO_TPM};
use nonos_lock::blob::{frame, split, Kind, BLOB_MAX, SEAL_ROOM};
use nonos_lock::{Record, RECORD_LEN};
use nonos_vault::OVERHEAD as VAULT_OVERHEAD;
use nonos_vault::{seal as vault_seal, OVERHEAD, ROOT_LABEL};

use crate::vault::{open_either, Sealed, VaultError};

const RECORD: &[u8] = b"keyring.lock.verifier";

const _: () = assert!(OVERHEAD <= SEAL_ROOM, "the vault's framing outgrew the blob");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// This machine gives no key for it now: a sealed blob after the boot
    /// state changed, or a plain blob on a machine that has a TPM.
    NoKey,
    /// The TPM did not give the key this time and may the next.
    NotNow,
    /// Not a record of this machine's.
    Malformed,
}

fn wipe(buf: &mut [u8]) {
    nonos_lock::wipe::secure_zero(buf);
}

/// A sealed record's length in a blob that carries homes after it.
const SEALED_RECORD_LEN: usize = RECORD_LEN + VAULT_OVERHEAD;

/// The blob for `record`, and after it `homes`, the sealed master of the
/// kept homes: sealed, or plain where there is no TPM, which keeps no
/// homes. Empty when neither can be made (a TPM that refuses this boot
/// state, or no entropy): the record then lasts this boot only.
pub fn make(record: &Record, homes: Option<&[u8]>) -> Vec<u8> {
    let mut plain = record.encode();
    let mut out = [0u8; BLOB_MAX];
    let n = match machine_key(ROOT_LABEL) {
        Ok(mut root) => {
            let n = seal(&root, &plain, homes, &mut out);
            wipe(&mut root);
            n
        }
        Err(MACHINE_KEY_NO_TPM) => frame(Kind::Plain, &plain, &mut out),
        Err(_) => None,
    };
    wipe(&mut plain);
    let blob = n.map(|n| out[..n].to_vec()).unwrap_or_default();
    wipe(&mut out);
    blob
}

fn seal(
    root: &[u8; 32],
    plain: &[u8; RECORD_LEN],
    homes: Option<&[u8]>,
    out: &mut [u8; BLOB_MAX],
) -> Option<usize> {
    let mut draw = [0u8; 32];
    if !crate::entropy::gather_secret(&mut draw) {
        return None;
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&draw[..12]);
    wipe(&mut draw);
    let mut sealed = [0u8; RECORD_LEN + SEAL_ROOM + nonos_lock::blob::HOMES_ROOM];
    let n = vault_seal(root, RECORD, plain, &nonce, &mut sealed).ok();
    let framed = n
        .and_then(|n| join(&mut sealed, n, homes))
        .and_then(|(kind, n)| frame(kind, &sealed[..n], out));
    wipe(&mut sealed);
    framed
}

/// The kind and length of a sealed record of `n` bytes in `buf` with
/// `homes` put after it; None when they do not fit as a blob reads them back.
fn join(buf: &mut [u8], n: usize, homes: Option<&[u8]>) -> Option<(Kind, usize)> {
    let Some(h) = homes else { return Some((Kind::Sealed, n)) };
    if n != SEALED_RECORD_LEN
        || h.len() != crate::home::seal::MASTER_SEALED_LEN
        || n + h.len() > buf.len()
    {
        return None;
    }
    buf[n..n + h.len()].copy_from_slice(h);
    Some((Kind::SealedHomes, n + h.len()))
}

/// The record in `bytes`, as `make` wrote it on this machine, under which
/// root a sealed one opened, and the sealed master of the homes it carries:
/// a record sealed under the legacy root (ledger H-21) is to be made again,
/// so the shell replaces the blob any capsule holding Crypto could open.
pub fn read(bytes: &[u8]) -> Result<(Record, Sealed, Option<Vec<u8>>), ReadError> {
    let (kind, body) = split(bytes).ok_or(ReadError::Malformed)?;
    if kind == Kind::SealedHomes {
        if body.len() != SEALED_RECORD_LEN + crate::home::seal::MASTER_SEALED_LEN {
            return Err(ReadError::Malformed);
        }
        let (record, homes) = body.split_at(SEALED_RECORD_LEN);
        return sealed_record(record).map(|(r, s)| (r, s, Some(homes.to_vec())));
    }
    match kind {
        Kind::Plain => match machine_key(ROOT_LABEL) {
            Err(MACHINE_KEY_NO_TPM) => {
                Record::decode(body).map(|r| (r, Sealed::Bound, None)).ok_or(ReadError::Malformed)
            }
            Ok(mut root) => {
                wipe(&mut root);
                Err(ReadError::NoKey)
            }
            Err(rc) => Err(without_key(VaultError::of_key(rc))),
        },
        Kind::Sealed => sealed_record(body).map(|(r, s)| (r, s, None)),
        Kind::SealedHomes => Err(ReadError::Malformed),
    }
}

fn sealed_record(body: &[u8]) -> Result<(Record, Sealed), ReadError> {
    let mut plain = [0u8; RECORD_LEN];
    let record = match open_either(RECORD, body, &mut plain) {
        Ok((RECORD_LEN, sealed)) => {
            Record::decode(&plain).map(|r| (r, sealed)).ok_or(ReadError::Malformed)
        }
        Ok(_) => Err(ReadError::Malformed),
        Err(e) => Err(without_key(e)),
    };
    wipe(&mut plain);
    record
}

/// What a record that did not open is, by why it did not.
fn without_key(e: VaultError) -> ReadError {
    match e {
        VaultError::NoKey => ReadError::NoKey,
        VaultError::NotNow => ReadError::NotNow,
        _ => ReadError::Malformed,
    }
}
