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

//! The serial floor of each role (H-55): how far the TPM counter of the role has risen
//! above its base, the pair the loader defines beside its boot pair
//! (nonos-bootloader/src/security/tpm_nv/pair.rs: packages 0x01000024/25,
//! models 0x01000026/27) and writes only under the policy of the release. A drive
//! whose signed serial is below the floor of its role is not kept.
//!
//! Read once a boot, on the first pass that asks: the floor rises only by a
//! release-approved increment, never during the boot, until the kernel
//! raises it. A machine without the pair, or whose TPM does not answer,
//! keeps the floor at 0 (docs/security/holes.md, H-55).

use spin::Once;

static FLOOR: [Once<u64>; 2] = [Once::new(), Once::new()];

/// The TPM indices of `role` pair.
pub(crate) const fn pair_of(role: u8) -> Option<(u32, u32)> {
    match role {
        1 => Some((0x0100_0024, 0x0100_0025)),
        2 => Some((0x0100_0026, 0x0100_0027)),
        _ => None,
    }
}

/// The floor of `role`, 0 for a role without a pair or a pair not read.
pub(super) fn floor(role: u8) -> u64 {
    let Some((counter, base)) = pair_of(role) else { return 0 };
    *FLOOR[usize::from(role) - 1].call_once(|| {
        match crate::security::tpm::boot_reads::pair_floor(counter, base) {
            Ok(f) => f,
            Err(_) => {
                crate::log::warn!("[DRIVE] role {} floor unread: kept at 0", role);
                0
            }
        }
    })
}
