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

//! The floor shadow's field in the key header sector (NKA-2026-006): bytes
//! 116..128, which the key header leaves unused, hold `SHDW` (u32,
//! little-endian 0x5744_4853) and the highest rollback index this
//! installation accepted (u64, little-endian). Outside the sealed key and
//! its associated data, so writing it opens nothing; plain, so the loader,
//! which holds no volume key, reads it before the kernel runs
//! (nonos-bootloader/src/loader/file/floor_shadow.rs). Pure.

pub(super) const SHADOW_MAGIC: u32 = 0x5744_4853;
pub(super) const SHADOW_AT: usize = 116;
const KEY_MAGIC: &[u8; 8] = b"NONOSDK1";

/// The shadow `sector` holds; `None` for no key header or no shadow.
pub(super) fn shadow_of(sector: &[u8; 512]) -> Option<u64> {
    if &sector[..8] != KEY_MAGIC {
        return None;
    }
    let magic = u32::from_le_bytes(sector[SHADOW_AT..SHADOW_AT + 4].try_into().ok()?);
    if magic != SHADOW_MAGIC {
        return None;
    }
    Some(u64::from_le_bytes(sector[SHADOW_AT + 4..SHADOW_AT + 12].try_into().ok()?))
}

/// `sector` with its shadow raised to `index`; `None` when the sector is no
/// key header, or its shadow is already at or above `index`. A shadow is
/// never lowered: it is the highest index the installation accepted.
pub(super) fn raised(sector: &[u8; 512], index: u64) -> Option<[u8; 512]> {
    if &sector[..8] != KEY_MAGIC || shadow_of(sector).is_some_and(|s| s >= index) {
        return None;
    }
    let mut out = *sector;
    out[SHADOW_AT..SHADOW_AT + 4].copy_from_slice(&SHADOW_MAGIC.to_le_bytes());
    out[SHADOW_AT + 4..SHADOW_AT + 12].copy_from_slice(&index.to_le_bytes());
    Some(out)
}
