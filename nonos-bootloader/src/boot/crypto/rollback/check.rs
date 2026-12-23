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

use crate::handoff::types::HeldTo;
use crate::image_format::{has_production_footer, parse_image_footer};

use crate::menu::SecurityMode;

/// The floor the image is held to; the boot stops here when it is below it.
pub fn check_rollback(
    st: &mut SystemTable<Boot>,
    data: &[u8],
    mode: SecurityMode,
    gop: bool,
) -> HeldTo {
    use crate::display::boot::ledger::{live, ROLLBACK};
    use crate::display::{text::Text, StageStatus};
    live::event(ROLLBACK, StageStatus::Running);
    if !has_production_footer(data) {
        live::note(ROLLBACK, Text::new().push(b"no footer: development image"));
        live::event(ROLLBACK, StageStatus::Unchecked);
        return HeldTo::default();
    }
    let parsed = match parse_image_footer(data) {
        Ok(parsed) => parsed,
        Err(_) => {
            live::note(ROLLBACK, Text::new().push(b"footer unreadable"));
            live::event(ROLLBACK, StageStatus::Unchecked);
            return HeldTo::default();
        }
    };
    // Gate on rollback_index, the field bound into the kernel signature
    // (hash || rollback_index). image_version is not signed, so a replayed
    // old-but-validly-signed kernel could carry any image_version and defeat
    // the floor; rollback_index cannot be altered without breaking the
    // signature that was already verified before this runs.
    let rollback_index = parsed.footer.rollback_index as u64;
    super::floor::enforce_floor(st, mode, gop, rollback_index)
}
