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

//! The rollback floor over the TCG2 protocol of the firmware.

use super::authorize::Policy;
use super::floor_seq::raise_with;
use super::pair::{Pair, BOOT, DRIVE_MODELS, DRIVE_PACKAGES};
use super::pair_read::{pair_read_with, PairRead};
use super::pcr4::pcr4_with;
use crate::log::logger::log_info;
use crate::security::tpm_extend::{submit_tpm_command, tpm_present};
use crate::security::{audit, AuditEvent};
use uefi::table::boot::BootServices;

/// The base of the protected pair is gone while its counter has been written: it
/// was deleted, and the floor is not begun again (NKA-2026-006).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseDeleted;

/// The rollback floor of the TPM, `Ok(None)` without a TPM or a readable protected
/// pair, `Err(BaseDeleted)` when its base was deleted. A base set on this
/// read is said and audited: a new TPM, a cleared one, or the first boot
/// after the old pair.
pub fn read_floor(bs: &BootServices, policy: &Policy) -> Result<Option<u64>, BaseDeleted> {
    if !tpm_present(bs) {
        return Ok(None);
    }
    let submit = |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok();
    match pair_read_with(submit, policy, BOOT) {
        PairRead::Floor { floor, set } => {
            if set {
                log_info("rollback", "floor base set on the protected tpm pair");
                audit(AuditEvent::PolicyEnforced, 0, b"rollback floor base set");
            }
            Ok(Some(floor))
        }
        PairRead::BaseDeleted => Err(BaseDeleted),
        PairRead::Unreadable => Ok(None),
    }
}

/// Raise the floor to `target`; false without a TPM or when an increment fails.
pub fn commit_floor(bs: &BootServices, policy: &Policy, target: u64) -> bool {
    if !tpm_present(bs) {
        return false;
    }
    raise_with(|cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok(), policy, target)
}

/// PCR 4 now, the value the approvals of the floor must name; `None` without a TPM.
pub fn read_pcr4(bs: &BootServices) -> Option<[u8; 32]> {
    if !tpm_present(bs) {
        return None;
    }
    pcr4_with(|cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok())
}

/// The data drives' serial floors (H-55), one pair per role, defined and
/// begun as the boot pair is when absent, so the kernel finds them. Said,
/// never fatal: a machine whose TPM refuses them keeps each floor at 0.
pub fn start_drive_floors(bs: &BootServices, policy: &Policy) {
    if !tpm_present(bs) {
        return;
    }
    for (pair, role) in [(DRIVE_PACKAGES, "packages"), (DRIVE_MODELS, "models")] {
        let submit = |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok();
        say_drive(role, pair, pair_read_with(submit, policy, pair));
    }
}

fn say_drive(role: &str, pair: Pair, read: PairRead) {
    let line = match read {
        PairRead::Floor { set, .. } => alloc::format!(
            "{role} drive floor read at {:#x}{}",
            pair.counter,
            if set { ", base set" } else { "" }
        ),
        PairRead::BaseDeleted => {
            alloc::format!("{role} drive floor: base at {:#x} deleted", pair.base)
        }
        PairRead::Unreadable => alloc::format!("{role} drive floor unreadable; kept at 0"),
    };
    log_info("drive-floor", &line);
}
