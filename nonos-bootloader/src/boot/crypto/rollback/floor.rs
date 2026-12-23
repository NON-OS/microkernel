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

//! The kernel image held to the rollback floor, by profile: the protected TPM
//! the floor of pair, raised to the floor shadow of the data volume (NKA-2026-006).

use uefi::prelude::*;

use super::held::held_to;
use crate::boot::util::fatal_reset;
use crate::display::boot::ledger::{live, ROLLBACK};
use crate::display::text::Text;
use crate::display::{log_warn, show_error_screen};
use crate::handoff::types::HeldTo;
use crate::loader::file::read_floor_shadow;
use crate::log::logger::{log_error, log_info_st};
use crate::menu::SecurityMode;
use crate::security::{audit, floor_rule, read_floor, AuditEvent, BaseDeleted, Floor};
use alloc::format;

pub(super) fn enforce_floor(
    st: &mut SystemTable<Boot>,
    mode: SecurityMode,
    gop: bool,
    index: u64,
) -> HeldTo {
    let tpm = match super::policy::floor_policy(st).map(|p| read_floor(st.boot_services(), &p)) {
        Some(Ok(floor)) => floor,
        Some(Err(BaseDeleted)) => {
            deleted_base(st, mode, gop);
            return HeldTo::default();
        }
        None => None,
    };
    let shadow = read_floor_shadow(st.boot_services());
    let found = |v: Option<u64>| if v.is_some() { "read" } else { "none" };
    log_info_st(st, "rollback", &format!("tpm floor {}, shadow {}", found(tpm), found(shadow)));
    let rule = floor_rule(tpm, shadow, mode.requires_tpm());
    match rule {
        Floor::Held(floor) => held(st, mode, floor, index),
        Floor::ShadowOnly(floor) => {
            log_info_st(st, "rollback", "no TPM floor: held to the data volume's shadow");
            audit(AuditEvent::PolicyEnforced, 0, b"rollback floor from the shadow only");
            if gop {
                log_warn(b"No TPM floor: rollback held by the record on the disk alone");
            }
            held(st, mode, floor, index);
        }
        Floor::Refuse => {
            log_error("rollback", "this profile needs a TPM rollback floor; none could be read");
            let msg = format!(
                "{} needs a TPM: its rollback floor keeps an older signed kernel from booting",
                mode.label()
            );
            show_error_screen(msg.as_bytes());
            live::event(ROLLBACK, crate::display::StageStatus::Failed);
            fatal_reset(st, "profile requires a TPM rollback floor");
        }
        Floor::Unprotected => {
            log_info_st(st, "rollback", "no TPM floor: an older signed kernel would boot");
            live::note(ROLLBACK, Text::new().dec(index).push(b", no TPM floor"));
            live::event(ROLLBACK, crate::display::StageStatus::Unchecked);
            audit(AuditEvent::PolicyEnforced, 0, b"rollback floor off: no TPM counter");
            if gop {
                log_warn(b"No TPM: rollback protection is off");
            }
        }
    }
    held_to(rule)
}

/*
 * The base of the pair was deleted while its counter stays (NKA-2026-006): the
 * floor is not begun again at 0. A profile that signs its kernel stops here;
 * a TPM clear in the firmware deletes both, and the next boot starts the pair
 * again, held to the floor shadow of the data volume.
 */
fn deleted_base(st: &mut SystemTable<Boot>, mode: SecurityMode, gop: bool) {
    log_error("rollback", "the tpm floor base was deleted; its counter remains");
    audit(AuditEvent::PolicyEnforced, 0, b"rollback floor base deleted");
    if !mode.requires_signature() {
        live::event(ROLLBACK, crate::display::StageStatus::Unchecked);
        if gop {
            log_warn(b"The TPM rollback floor was tampered with: rollback protection is off");
        }
        return;
    }
    show_error_screen(
        b"The rollback record in the TPM was deleted. Clear the TPM in the firmware setup to start it again; the record on the disk keeps older kernels out.",
    );
    live::event(ROLLBACK, crate::display::StageStatus::Failed);
    fatal_reset(st, "rollback floor base deleted");
}

/* The index of the image against `floor`, refused below it when the profile signs. */
fn held(st: &mut SystemTable<Boot>, mode: SecurityMode, floor: u64, index: u64) {
    let seen = Text::new().dec(index).push(if index < floor { b" < " } else { b" \xB3 " });
    live::note(ROLLBACK, seen.dec(floor));
    if index < floor && mode.requires_signature() {
        log_error("rollback", "rollback index below the floor");
        let msg = format!("Rollback: floor {} above image index {}", floor, index);
        show_error_screen(msg.as_bytes());
        live::event(ROLLBACK, crate::display::StageStatus::Failed);
        fatal_reset(st, "rollback index below the floor");
    }
    let status = if index < floor {
        crate::display::StageStatus::Unchecked
    } else {
        crate::display::StageStatus::Success
    };
    live::event(ROLLBACK, status);
}
