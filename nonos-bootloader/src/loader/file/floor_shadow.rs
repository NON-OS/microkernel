// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Where the floor shadow lies on a NONOS disk and what it holds
//! (NKA-2026-006). The shadow is the highest rollback index this installation
//! accepted, a plain field of the data volume's key header: the sector after
//! the plan, found by the plan partition's type in the GPT, or at the fixed
//! sector a disk without NONOS partitions uses (the kernel's
//! hardware/block_device/gpt/places.rs and fixed.rs). The key header's bytes
//! 0..116 are its own; the shadow takes 116..128, which it leaves unused.
//! The kernel writes it after a boot (fs/blockfs_volume); the loader only
//! reads it. Pure, so the host proofs mount it as it is.

/// The plan partition's type, as stored in a GPT entry.
pub const NONOS_PLAN: [u8; 16] = [
    0xD3, 0xE6, 0x5A, 0x6F, 0xE5, 0x8F, 0x36, 0x48, 0xBA, 0x18, 0x81, 0x9E, 0x9F, 0xAC, 0xC9, 0x00,
];
/// The plan's sector on a disk without NONOS partitions; the key header is
/// the next one.
pub const FIXED_PLAN_LBA: u64 = 245_760;
/// The key header's magic, at its first byte.
pub const KEY_MAGIC: &[u8; 8] = b"NONOSDK1";
/// `SHDW`, little-endian, then the index, little-endian.
pub const SHADOW_MAGIC: u32 = 0x5744_4853;
pub const SHADOW_AT: usize = 116;

/// The key header's sector: after the one plan partition the GPT `entries`
/// (each `size` bytes) name, or after the fixed plan when they name none.
/// Two plan partitions name no plan, as the kernel reads them.
pub fn key_lba(entries: &[u8], size: usize) -> Option<u64> {
    if size < 48 {
        return Some(FIXED_PLAN_LBA + 1);
    }
    let mut plans = entries.chunks_exact(size).filter(|e| e[..16] == NONOS_PLAN);
    let Some(plan) = plans.next() else {
        return Some(FIXED_PLAN_LBA + 1);
    };
    if plans.next().is_some() {
        return None;
    }
    let first = u64::from_le_bytes(plan[32..40].try_into().ok()?);
    let last = u64::from_le_bytes(plan[40..48].try_into().ok()?);
    (last > first).then_some(first + 1)
}

/// The shadow a key header sector holds; `None` for a sector that is no key
/// header or holds no shadow.
pub fn shadow(sector: &[u8]) -> Option<u64> {
    if sector.get(..8)? != KEY_MAGIC {
        return None;
    }
    let magic = u32::from_le_bytes(sector.get(SHADOW_AT..SHADOW_AT + 4)?.try_into().ok()?);
    if magic != SHADOW_MAGIC {
        return None;
    }
    Some(u64::from_le_bytes(sector.get(SHADOW_AT + 4..SHADOW_AT + 12)?.try_into().ok()?))
}
