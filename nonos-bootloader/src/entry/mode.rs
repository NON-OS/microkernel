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
use nonos_boot::bootmenu;
use nonos_boot::menu::{BootIntent, SecurityMode};
use nonos_boot::security::SecurityContext;
use uefi::prelude::*;

/// The mode and intent the checks run under. A quiet boot takes the default
/// entry at once and leaves the menu for a key (late.rs); every other boot
/// asks the menu first.
pub fn select_security_mode(
    st: &mut SystemTable<Boot>,
    dev_override: bool,
    security: &SecurityContext,
) -> Result<(SecurityMode, BootIntent), Status> {
    if dev_override {
        let _ = st.stdout().output_string(uefi::cstr16!("[WARN] DEV MODE - SECURITY BYPASSED\r\n"));
        return Ok((SecurityMode::Development, BootIntent::Run));
    }
    let action = if bootmenu::started_quiet() {
        bootmenu::default_action()
    } else {
        bootmenu::run(st, security)
    };
    Ok((resolve_action(st, action)?, BootIntent::of(action)))
}
