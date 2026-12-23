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

//! The key that seals this wallet's history on the disk.

use super::call::{keyring_call, wipe};
use super::constants::{HDR_LEN, OP_HISTORY_KEY};

pub fn history_key(port: u32, owner_pid: u32, wallet_id: u32) -> Result<[u8; 32], i32> {
    let mut payload = [0u8; 8];
    payload[..4].copy_from_slice(&owner_pid.to_le_bytes());
    payload[4..].copy_from_slice(&wallet_id.to_le_bytes());
    let mut rx = keyring_call(port, OP_HISTORY_KEY, &payload, 32)?;
    let key = rx.get(HDR_LEN..).and_then(|b| <[u8; 32]>::try_from(b).ok());
    wipe(&mut rx);
    key.ok_or(-11)
}
