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

//! The menu a key asked for during a quiet boot, opened once the kernel is
//! loaded, measured, its signatures and attestation checked and its image
//! read, and before the rollback floor is committed or anything is handed
//! over. When the entry chosen runs under another mode than the one the
//! checks ran under, the policy and the checks run again under it, so every
//! check the boot passes is the one its mode asks for.

use super::action::resolve_action;
use nonos_boot::boot::enforce_policy;
use nonos_boot::bootmenu;
use nonos_boot::display::{draw_status_line, init_boot_screen, set_quiet};
use nonos_boot::menu::{BootIntent, SecurityMode};
use nonos_boot::security::SecurityContext;
use uefi::prelude::*;

/// The entry chosen, when a key asked for the menu; None otherwise.
pub fn late_choice(
    st: &mut SystemTable<Boot>,
    gop: bool,
    security: &SecurityContext,
) -> Option<(SecurityMode, BootIntent)> {
    if !bootmenu::asked() {
        return None;
    }
    set_quiet(false);
    let action = bootmenu::run(st, security);
    let mode = resolve_action(st, action).ok()?;
    enforce_policy(security, st, gop, mode);
    if gop {
        init_boot_screen();
        draw_status_line(security.secure_boot_enabled, security.measured_boot_active, false);
    }
    Some((mode, BootIntent::of(action)))
}
