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

//! The addresses of further accounts of the open phrase, from the keyring;
//! no key is made for them.

use alloc::vec::Vec;

use super::call::keyring_call;
use super::constants::{HDR_LEN, OP_WALLET_ADDRESSES};
use crate::wallet::accounts::scan::Look;

pub fn wallet_addresses(
    port: u32,
    owner_pid: u32,
    root: u32,
    look: &Look,
) -> Result<Vec<[u8; 20]>, i32> {
    let mut payload = [0u8; 17];
    payload[..4].copy_from_slice(&owner_pid.to_le_bytes());
    payload[4..8].copy_from_slice(&root.to_le_bytes());
    payload[8..12].copy_from_slice(&u32::from(look.from).to_le_bytes());
    payload[12..16].copy_from_slice(&u32::from(look.count).to_le_bytes());
    payload[16] = u8::from(look.branched);
    let count = usize::from(look.count);
    let rx = keyring_call(port, OP_WALLET_ADDRESSES, &payload, count * 20)?;
    let (all, rest) = rx.get(HDR_LEN..).ok_or(-11)?.as_chunks::<20>();
    (all.len() == count && rest.is_empty()).then(|| all.to_vec()).ok_or(-11)
}
