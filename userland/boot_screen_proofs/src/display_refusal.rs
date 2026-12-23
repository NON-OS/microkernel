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

//! The advice tables of a refusal, and its screen without the wait for a key
//! (display/boot/error.rs).

#[path = "../../../nonos-bootloader/src/display/boot/refusal/advice.rs"]
mod advice;
#[path = "../../../nonos-bootloader/src/display/boot/refusal/kernel.rs"]
mod kernel;
#[path = "../../../nonos-bootloader/src/display/boot/refusal/platform.rs"]
mod platform;
#[path = "../../../nonos-bootloader/src/display/boot/refusal/policy.rs"]
mod policy;

pub use advice::{advice, Advice};
pub use kernel::KERNEL;
pub use platform::PLATFORM;
pub use policy::POLICY;

use crate::display::boot::ledger::live::refused;
use crate::display::scenes::{show, Scene};
use crate::display::tui::model::Refusal;
use crate::display::tui::screen::load;

/// The refusal for `reason` over the checks as they stand.
pub fn paint(reason: &'static [u8]) {
    let a = advice(reason, false);
    refused(|v| {
        let r = Refusal {
            title: a.title,
            what: a.what,
            remedy: a.remedy,
            reason,
            checks: v.copied(),
            restart_in_s: Some(30),
        };
        show(Scene::Load, |c, s| load::refused(c, s, &r, &[(b"Any key", b"Restart now")]));
    });
}
