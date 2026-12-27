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
//! Read on the first pass that asks, and kept for the boot once the TPM has
//! answered: the floor rises only by a release-approved increment, never
//! during the boot, until the kernel raises it. What each answer leaves the
//! drive check to go by is floor_rule.rs: a read that failed is no floor, and
//! the drive check of the role waits for the next pass to read it again.

use spin::Mutex;

use super::floor_rule::{kept, known, Read};
use crate::security::tpm::error::TpmError;
use crate::security::tpm::machine_key::KeyError;

static FLOOR: [Mutex<Option<u64>>; 2] = [Mutex::new(None), Mutex::new(None)];

/// The TPM indices of `role` pair.
pub(crate) const fn pair_of(role: u8) -> Option<(u32, u32)> {
    match role {
        1 => Some((0x0100_0024, 0x0100_0025)),
        2 => Some((0x0100_0026, 0x0100_0027)),
        _ => None,
    }
}

/// The floor of `role`, 0 for a role without a pair, `None` while unknown.
pub(super) fn floor(role: u8) -> Option<u64> {
    let Some((counter, base)) = pair_of(role) else { return Some(0) };
    let slot = &FLOOR[usize::from(role) - 1];
    if let Some(f) = *slot.lock() {
        return Some(f);
    }
    let read = match crate::security::tpm::boot_reads::defined_pair_floor(counter, base) {
        Ok(Some(f)) => Read::Floor(f),
        Ok(None) => Read::NoPair,
        Err(KeyError::Tpm(TpmError::NotPresent)) => Read::NoTpm,
        Err(_) => Read::Failed,
    };
    if kept(read) {
        *slot.lock() = known(read);
    }
    if known(read).is_none() {
        crate::log::warn!("[DRIVE] role {} floor unread: its drive waits for the next pass", role);
    }
    known(read)
}
