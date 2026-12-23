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

use uefi::prelude::*;

use crate::boot::util::fatal_reset;
use crate::image_format::{has_production_footer, parse_image_footer};
use crate::loader::file::read_floor_shadow;
use crate::log::logger::{log_error, log_info_st};

use crate::menu::SecurityMode;
use crate::security::{commit_floor, raise_target, start_drive_floors};

/// The rollback index this boot accepted, for the handoff (the volume service
/// keeps the highest in the floor shadow); `None` for an image with none.
pub fn commit_rollback(
    st: &mut SystemTable<Boot>,
    data: &[u8],
    mode: SecurityMode,
    gop: bool,
) -> Option<u64> {
    if !has_production_footer(data) {
        return None;
    }
    let parsed = match parse_image_footer(data) {
        Ok(parsed) => parsed,
        Err(e) => {
            if mode.requires_signature() {
                log_error("rollback", "kernel version footer parse failed");
                fatal_reset(st, e.as_str());
            }
            return None;
        }
    };
    // Raise the floor toward the signed rollback_index, the authenticated field
    // the check gates on. image_version is unsigned and must not drive it.
    let rollback_index = parsed.footer.rollback_index as u64;
    let shadow = read_floor_shadow(st.boot_services());
    let target = raise_target(shadow, rollback_index, mode.requires_tpm());
    let committed = super::policy::floor_policy(st)
        .is_some_and(|p| commit_floor(st.boot_services(), &p, target, shadow));
    if committed {
        log_info_st(st, "rollback", "tpm rollback floor committed");
        if target < rollback_index {
            log_info_st(st, "rollback", "it rises to this kernel once the kernel came up");
        }
        // The data drives' floors beside it, under the same policy (H-55).
        if let Some(p) = super::policy::floor_policy(st) {
            start_drive_floors(st.boot_services(), &p);
        }
    } else {
        super::raise::raise_failed(st, mode, gop, target);
    }
    Some(rollback_index)
}
