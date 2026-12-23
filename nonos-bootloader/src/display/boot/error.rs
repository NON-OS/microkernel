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

use super::refusal::{advice, draw_card, hold, HOLD_S};
use crate::display::gop::{get_dimensions, is_initialized};
use crate::display::term::serial::{Serial, PRESENT};
use crate::display::tui::model::Refusal;
use crate::display::tui::text;

/// Show why the boot was refused and what to do, then hold the screen until
/// a key or 30 s. The caller then restarts; nothing here changes that.
pub fn show_error_screen(msg: &[u8]) {
    mirror(msg);
    if !is_initialized() {
        return;
    }
    let (w, h) = get_dimensions();
    if w == 0 || h == 0 {
        return;
    }
    ask_menu_next();
    let scene = draw_card(&advice(msg), msg);
    hold(&scene);
}

/// Ask the next boot to show the menu first, so another entry can be chosen
/// before the same refusal comes round again.
fn ask_menu_next() {
    let ptr = crate::log::get_system_table();
    if ptr.is_null() {
        return;
    }
    // SAFETY: the logger keeps the firmware system table, non-null (checked
    // above) and valid until ExitBootServices, which a refusal never reaches.
    let st = unsafe { &*ptr };
    let _ = crate::boot_entry::write_menu_next(st.runtime_services(), true);
}

/// The refusal on the serial console, in the same words, before the screen
/// and whether or not there is one. The checks up to it are already there,
/// written as they settled.
fn mirror(msg: &[u8]) {
    if !PRESENT {
        return;
    }
    let a = advice(msg);
    let held = is_initialized() && !crate::log::get_boot_services().is_null();
    let r = Refusal {
        title: a.title,
        what: a.what,
        remedy: a.remedy,
        reason: msg,
        checks: None,
        restart_in_s: held.then_some(HOLD_S),
    };
    text::refusal(&mut Serial, &r);
}
