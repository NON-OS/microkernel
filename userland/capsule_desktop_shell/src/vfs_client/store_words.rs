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

//! The store status with both of its settled words, in one answer: the
//! code, whether the whole store settled, and whether the records the boot
//! asks about first are all in (capsule_vfs handlers/store_status.rs). A
//! vfs that sends no early word answers with the whole one.

use alloc::vec;

use super::call::call;
use super::constants::{HDR_LEN, OP_STORE_STATUS};

fn word(rx: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(rx.get(at..at + 4)?.try_into().ok()?))
}

pub fn store_words() -> Option<(u32, bool, bool)> {
    let mut rx = vec![0u8; HDR_LEN + 16];
    let total = call(OP_STORE_STATUS, &[], &mut rx)?;
    let body = rx.get(HDR_LEN + 4..total.min(rx.len()))?;
    let settled = word(body, 4)? != 0;
    let early = word(body, 8).map_or(settled, |w| w != 0);
    Some((word(body, 0)?, settled, early))
}
