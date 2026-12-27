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

//! Opening a record under this capsule's bound root, or, for a record sealed
//! before the root was bound, under the legacy one (ledger H-21). The caller
//! is told which, so a record opened under the legacy root is sealed again at
//! once and the copy anyone could open is replaced where it is kept.

use nonos_vault::open as vault_open;

use super::error::VaultError;
use super::root::{legacy_root, machine_root};
use super::wipe::{wipe32, wipe_slice};

/// Which root a record opened under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sealed {
    /// This capsule's bound root: nothing to do.
    Bound,
    /// The legacy root: seal it again and hand the new blob back.
    Legacy,
}

/// Open `bytes` as `record` into `out`, trying the bound root first.
/// NoKey only when neither root can be had (no TPM, or a boot state the
/// machine key is not given in), NotNow when a root the TPM may still give
/// was not tried; otherwise the last opening's error. `out` is scrubbed
/// after every failed opening, which may have written into it before the tag
/// was checked.
pub fn open_either(
    record: &[u8],
    bytes: &[u8],
    out: &mut [u8],
) -> Result<(usize, Sealed), VaultError> {
    let mut last = VaultError::NoKey;
    let mut later = false;
    let bound: fn() -> Result<[u8; 32], i64> = machine_root;
    for (root, sealed) in [(bound, Sealed::Bound), (legacy_root, Sealed::Legacy)] {
        let mut root = match root() {
            Ok(root) => root,
            Err(rc) => {
                later |= VaultError::of_key(rc) == VaultError::NotNow;
                continue;
            }
        };
        let opened = vault_open(&root, record, bytes, out);
        wipe32(&mut root);
        match opened {
            Ok(n) => return Ok((n, sealed)),
            Err(e) => {
                wipe_slice(out);
                last = VaultError::from(e);
            }
        }
    }
    Err(if later { VaultError::NotNow } else { last })
}
