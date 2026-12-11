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
//! The vault alone has no rollback guard: a copy of an older sealed table
//! would open on the same machine and hand back a forgotten key. So every
//! sealed table carries a generation, and `open_table` refuses one below a
//! floor the caller reads from a TPM NV counter, which only counts up.
//!
//! Forgetting runs in this order, and is safe to stop at any step:
//!
//! 1. `forget` or `forget_label`, then `seal_table` at the counter plus one,
//!    written over the old table.
//! 2. The counter advanced to that generation. From here every older copy
//!    is refused.
//!
//! Stopped between the two, the new table opens (its generation is above the
//! floor) and the caller advances the counter to it when it opens.

use alloc::vec;
use alloc::vec::Vec;

use nonos_seal::NONCE_LEN;

use crate::encode::{decode, encode};
use crate::error::MemoryError;
use crate::keys::KeyTable;
use crate::wipe::wipe;

/// The vault record name the table is sealed under.
pub const TABLE_RECORD: &[u8] = b"memory.keys";

/// A table opened from its sealed bytes, and the generation it was sealed at.
pub struct Opened {
    pub keys: KeyTable,
    pub generation: u64,
}

/// The table sealed at `generation` under `root`, the machine root the TPM
/// derives, with a nonce from the TPM. The plaintext is wiped before this
/// returns.
/// The table of an amnesic session is refused before a byte of it is
/// encoded.
pub fn seal_table(
    keys: &KeyTable,
    generation: u64,
    root: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
) -> Result<Vec<u8>, MemoryError> {
    if keys.is_amnesic() {
        return Err(MemoryError::Amnesic);
    }
    let mut plain = encode(keys, generation);
    let mut out = vec![0u8; plain.len() + nonos_vault::OVERHEAD];
    let sealed = nonos_vault::seal(root, TABLE_RECORD, &plain, nonce, &mut out);
    wipe(&mut plain);
    let n = sealed.map_err(MemoryError::Vault)?;
    out.truncate(n);
    Ok(out)
}

/// The table a sealed blob holds, opened under `root`. A table sealed at a
/// generation below `floor`, the value of the TPM counter, is `Stale`.
pub fn open_table(root: &[u8; 32], blob: &[u8], floor: u64) -> Result<Opened, MemoryError> {
    let mut plain = vec![0u8; blob.len()];
    let opened = nonos_vault::open(root, TABLE_RECORD, blob, &mut plain);
    let table = opened.map_err(MemoryError::Vault).and_then(|n| decode(&plain[..n]));
    wipe(&mut plain);
    let (keys, generation) = table?;
    if generation < floor {
        return Err(MemoryError::Stale { generation, floor });
    }
    Ok(Opened { keys, generation })
}
