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

use super::action::resolve_action;
use nonos_boot::boot::enforce_policy;
use nonos_boot::bootmenu;
use nonos_boot::display::{init_boot_screen, set_quiet};
use nonos_boot::menu::{BootIntent, SecurityMode};
use nonos_boot::security::SecurityContext;
use uefi::prelude::*;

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
    let mode = nonos_boot::setup::harden(resolve_action(st, action).ok()?);
    enforce_policy(security, st, gop, mode);
    init_boot_screen();
    Some((mode, BootIntent::of(action)))
}
