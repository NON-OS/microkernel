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

//! Sealing entries and the index for this machine.
//!
//! Each is sealed with nonos_vault under the keyring's machine root, which
//! is bound to the keyring's own namespace (no other capsule can derive
//! it), under a record name of its own. The plaintext is wiped as soon as
//! it is sealed or refused.

use alloc::vec;
use alloc::vec::Vec;

use nonos_gitcred::wipe::wipe;
use nonos_vault::{open as vault_open, seal as vault_seal, OVERHEAD};

use crate::vault::root::machine_root;

// Credentials are sealed only under the root bound to the sealing
// capsule's namespace (H-21): the kernel derives it for the keyring alone.
// The unbound root it replaced ("nonos.vault.root.v1") is derivable by every
// Crypto holder, so this refuses to build against it, and a merge that left
// H-21 out cannot ship tokens sealed under a key a dozen capsules compute.
const _: () = assert!(
    nonos_vault::ROOT_LABEL[0] == 1,
    "git credentials need the vault root bound to the keyring (H-21)"
);

pub const ENTRY_RECORD: &[u8] = b"keyring.git.credential";
pub const INDEX_RECORD: &[u8] = b"keyring.git.index";

/// Why sealing or opening failed: no TPM key, no entropy, or bytes that do
/// not open (another machine's, or altered).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealError;

/// `plaintext` sealed under `record`, wiping `plaintext` either way.
pub fn seal(record: &[u8], mut plaintext: Vec<u8>) -> Result<Vec<u8>, SealError> {
    let sealed = seal_inner(record, &plaintext);
    wipe(&mut plaintext);
    sealed
}

fn seal_inner(record: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, SealError> {
    let mut draw = [0u8; 32];
    if !crate::entropy::gather_secret(&mut draw) {
        return Err(SealError);
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&draw[..12]);
    wipe(&mut draw);
    let mut root = machine_root().map_err(|_| SealError)?;
    let mut out = vec![0u8; plaintext.len() + OVERHEAD];
    let sealed = vault_seal(&root, record, plaintext, &nonce, &mut out);
    wipe(&mut root);
    match sealed {
        Ok(n) => {
            out.truncate(n);
            Ok(out)
        }
        Err(_) => {
            wipe(&mut out);
            Err(SealError)
        }
    }
}

/// `blob` opened under `record`. The caller wipes what it gets back.
pub fn open(record: &[u8], blob: &[u8]) -> Result<Vec<u8>, SealError> {
    if blob.len() <= OVERHEAD {
        return Err(SealError);
    }
    let mut root = machine_root().map_err(|_| SealError)?;
    let mut out = vec![0u8; blob.len() - OVERHEAD];
    let opened = vault_open(&root, record, blob, &mut out);
    wipe(&mut root);
    match opened {
        Ok(n) => {
            out.truncate(n);
            Ok(out)
        }
        Err(_) => {
            // A failed open can have written into the buffer before the tag
            // was checked.
            wipe(&mut out);
            Err(SealError)
        }
    }
}
