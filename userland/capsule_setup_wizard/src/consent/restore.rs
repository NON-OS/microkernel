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

//! Restoring a decision made on an earlier boot.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::{mk_getpid, mk_local_restore};
use nonos_policy_proto::setup_record::{asks_again, consent_token, CONSENT_LEN, CONSENT_PATH};

/// What the disk says about an earlier decision.
pub enum Restore {
    /// True when there was one and the kernel took it back.
    Known(bool),
    /// vfs has not finished loading the disk, so no token yet proves nothing.
    NotYet,
    /// A token was kept and the kernel refused it: the machine changed since,
    /// or the token was not made here. Setup asks again rather than grant.
    Refused,
}

/// Settled is read before the file: if staging ends between the two, the
/// read already saw the loaded store, so an absent token is really absent.
pub fn restore() -> Restore {
    let settled = !matches!(vfs::store_settled(), Ok(false));
    // One byte past the token, so a longer file fails the 32-byte
    // conversion below rather than giving up its prefix as a token.
    let raw = match vfs::read_file(mk_getpid(), CONSENT_PATH, (CONSENT_LEN + 1) as u32) {
        Ok(raw) => raw,
        Err(_) if !settled => return Restore::NotYet,
        Err(_) => return Restore::Known(false),
    };
    let Some(token) = consent_token(&raw) else {
        return Restore::Known(false);
    };
    let restored = mk_local_restore(&token) == 0;
    if asks_again(&raw, restored) {
        return Restore::Refused;
    }
    Restore::Known(restored)
}
