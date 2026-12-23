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
use crate::log::logger::{log_error, log_info_st, log_warn_st};
use crate::menu::SecurityMode;
use crate::security::{audit, disk_alone, floor_rule, read_floor, AuditEvent, Floor, NoFloor};
use alloc::format;

pub(super) fn enforce_floor(
    st: &mut SystemTable<Boot>,
    mode: SecurityMode,
    gop: bool,
    index: u64,
) -> HeldTo {
    let policy = super::policy::floor_policy(st);
    let shadow = read_floor_shadow(st.boot_services());
    let read = read_floor(st.boot_services(), policy.as_ref(), shadow);
    let words = read.words(shadow);
    let recovery = mode == SecurityMode::Recovery;
    let tpm = match read.for_rule(mode.requires_signature(), recovery, shadow) {
        Ok(floor) => floor,
        Err(why) => stopped(st, &why),
    };
    let disk = disk_alone(tpm, shadow);
    if disk {
        log_warn_st(st, "rollback", words.log);
        log_warn_st(st, "rollback", "held to the record on the disk alone");
        audit(AuditEvent::PolicyEnforced, 0, b"rollback floor from the shadow only");
        if gop {
            log_warn(words.panel);
            log_warn(b"Rollback is held by the record on the disk alone");
        }
    }
    let found = |v: Option<u64>| if v.is_some() { "read" } else { "none" };
    log_info_st(st, "rollback", &format!("tpm floor {}, shadow {}", found(tpm), found(shadow)));
    let rule = floor_rule(tpm, shadow, mode.requires_tpm());
    match rule {
        Floor::Held(floor) | Floor::ShadowOnly(floor) => held(st, mode, floor, index, disk),
        Floor::Refuse => {
            log_error("rollback", "this profile needs a TPM rollback floor");
            stopped(st, &words);
        }
        Floor::Unprotected => {
            log_warn_st(st, "rollback", words.log);
            log_warn_st(st, "rollback", "no TPM floor: an older signed kernel would boot");
            live::note(ROLLBACK, Text::new().dec(index).push(b", no TPM floor"));
            live::event(ROLLBACK, crate::display::StageStatus::Unchecked);
            audit(AuditEvent::PolicyEnforced, 0, b"rollback floor off");
            if gop {
                log_warn(words.panel);
                log_warn(b"Rollback protection is off");
            }
        }
    }
    held_to(rule, disk)
}

/* A floor may have been lost, or the profile needs one: the boot stops, and
 * the card says what to do (refusal/platform.rs). */
fn stopped(st: &mut SystemTable<Boot>, why: &NoFloor) -> ! {
    log_error("rollback", why.log);
    audit(AuditEvent::PolicyEnforced, 0, b"no rollback floor in the tpm");
    show_error_screen(why.stop.as_bytes());
    live::event(ROLLBACK, crate::display::StageStatus::Failed);
    fatal_reset(st, why.stop)
}

/* The index of the image against `floor`, refused below it when the profile
 * signs. A floor the disk alone holds is no check passed. */
fn held(st: &mut SystemTable<Boot>, mode: SecurityMode, floor: u64, index: u64, disk: bool) {
    let seen = Text::new().dec(index).push(if index < floor { b" < " } else { b" \xB3 " });
    let seen = seen.dec(floor).push(if disk { b", disk only" } else { b"" });
    live::note(ROLLBACK, seen);
    if index < floor && mode.requires_signature() {
        log_error("rollback", "rollback index below the floor");
        let msg = format!("Rollback: floor {} above image index {}", floor, index);
        show_error_screen(msg.as_bytes());
        live::event(ROLLBACK, crate::display::StageStatus::Failed);
        fatal_reset(st, "rollback index below the floor");
    }
    let status = if index < floor || disk {
        crate::display::StageStatus::Unchecked
    } else {
        crate::display::StageStatus::Success
    };
    live::event(ROLLBACK, status);
}
