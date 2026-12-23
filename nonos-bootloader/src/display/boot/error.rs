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

use super::ledger::live::refused;
use super::refusal::{advice, hold, HOLD_S};
use crate::display::scenes::{show, usable, Scene};
use crate::display::term::lines::{any, console, page, Lines};
use crate::display::tui::model::Refusal;
use crate::display::tui::screen::{load, Key};
use crate::display::tui::text;

const KEYS: [Key<'static>; 1] = [(b"Any key", b"Restart now")];

/// Show why the boot was refused and what to do, on the display and as lines,
/// then hold it where a person can read it until a key or 30 s. The caller
/// then restarts; nothing here changes that.
pub fn show_error_screen(msg: &[u8]) {
    let a = advice(msg, crate::setup::raised());
    let seen = (usable() || console()) && !crate::log::get_boot_services().is_null();
    let r = Refusal {
        title: a.title,
        what: a.what,
        remedy: a.remedy,
        reason: msg,
        checks: None,
        restart_in_s: seen.then_some(HOLD_S),
    };
    /* The checks first: the one that refused is marked and written there. */
    refused(|_| ());
    if any() {
        page();
        text::refusal(&mut Lines, &r);
    }
    ask_menu_next();
    if !seen {
        return;
    }
    hold(|left| {
        refused(|v| {
            let r = Refusal { checks: v.copied(), restart_in_s: Some(left), ..r };
            show(Scene::Load, |c, s| load::refused(c, s, &r, &KEYS));
        });
    });
}

/// Ask the next boot to show the menu first, so another entry can be chosen
/// before the same refusal comes round again. Asked with or without a screen: a
/// machine on a serial console alone has no other way to another entry.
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
