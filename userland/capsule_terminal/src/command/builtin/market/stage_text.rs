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

//! Where an install stands, as a phrase.

use alloc::format;
use alloc::string::String;

use nonos_libc::{mk_app_install_detail, MK_APP_INSTALL_DETAIL_MAX};
use nonos_market_proto::{install_detail, installed_line, reason, removal_only, Stage};

/// The Marketplace window's words for it, from the same table, with what
/// to do next: install or uninstall again when that could work, and nothing
/// when it cannot. A reason only an uninstall stops with says uninstall.
pub(super) fn stage_text(id: &[u8], stage: Stage) -> String {
    match stage {
        Stage::Idle => "not installed".into(),
        Stage::Queued => "queued, waiting for the installer to start".into(),
        Stage::Installing => "installing: downloading and checking every file".into(),
        Stage::Copying => {
            "installing: copying from this machine's install medium and checking every file".into()
        }
        Stage::Installed => String::from(installed_line(id)),
        /* The kernel's table does not say which was refused, so neither is named. */
        Stage::Refused => {
            "the system refused the last install or uninstall of it before it started; ask again"
                .into()
        }
        Stage::Removing => "uninstalling: taking away what its install put here".into(),
        Stage::Removed => "uninstalled: what its install put here is gone".into(),
        Stage::Failed(code) => {
            let said = reason(code);
            let verb = if removal_only(code) { "uninstall" } else { "install" };
            // Which package and which check, when the installer said.
            let mut buf = [0u8; MK_APP_INSTALL_DETAIL_MAX];
            let rc = mk_app_install_detail(id, &mut buf);
            let line = match install_detail(&buf, rc) {
                Some(detail) => format!("{}: {detail}", said.line),
                None => String::from(said.line),
            };
            match said.retry {
                true => format!("{line} (reason {code}); `market {verb}` again"),
                false => format!("{line} (reason {code})"),
            }
        }
    }
}
