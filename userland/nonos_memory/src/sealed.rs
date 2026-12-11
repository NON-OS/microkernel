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
//! The key table sealed to the machine with `nonos_vault`.
//!
//! Forgetting rewrites the sealed table without the forgotten key. The
//! vault has no rollback guard, so a copy of an older sealed table still
//! opens on the same machine: a forgotten key is gone only once every older
//! copy of the table is overwritten.

use alloc::vec;
use alloc::vec::Vec;

use nonos_seal::NONCE_LEN;

use crate::encode::{decode, encode};
use crate::error::MemoryError;
use crate::keys::KeyTable;
use crate::wipe::wipe;

/// The vault record name the table is sealed under.
pub const TABLE_RECORD: &[u8] = b"memory.keys";

/// The table sealed under `root`, the machine root the TPM derives, with a
/// nonce from the TPM. The plaintext is wiped before this returns.
pub fn seal_table(
    keys: &KeyTable,
    root: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
) -> Result<Vec<u8>, MemoryError> {
    let mut plain = encode(keys);
    let mut out = vec![0u8; plain.len() + nonos_vault::OVERHEAD];
    let sealed = nonos_vault::seal(root, TABLE_RECORD, &plain, nonce, &mut out);
    wipe(&mut plain);
    let n = sealed.map_err(MemoryError::Vault)?;
    out.truncate(n);
    Ok(out)
}

/// The table a sealed blob holds, opened under `root`.
pub fn open_table(root: &[u8; 32], blob: &[u8]) -> Result<KeyTable, MemoryError> {
    let mut plain = vec![0u8; blob.len()];
    let opened = nonos_vault::open(root, TABLE_RECORD, blob, &mut plain);
    let table = opened.map_err(MemoryError::Vault).and_then(|n| decode(&plain[..n]));
    wipe(&mut plain);
    table
}
