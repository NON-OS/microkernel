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

//! The plan for this boot, decided once when the display comes up, and the
//! keyboard watched while a quiet boot runs its checks. Nothing here waits:
//! a watch reads the key buffer once and returns.

use core::sync::atomic::{AtomicBool, Ordering};

use uefi::prelude::*;
use uefi::proto::console::text::{Input, Key};

use super::start_rule::{start_for, Start, QUIET_EVERYWHERE};
use crate::boot_entry::{menu_next, write_menu_next};
use crate::display::boot::{draw_log_card, set_quiet};
use crate::loader::file::boot_device;
use crate::log::get_boot_services;

static QUIET: AtomicBool = AtomicBool::new(false);
static ASKED: AtomicBool = AtomicBool::new(false);
static LEFT: AtomicBool = AtomicBool::new(false);

/// Decide how this boot starts and draw quietly from now on if it starts
/// quietly. A refusal recorded by the last boot is read and cleared here.
pub fn plan(st: &SystemTable<Boot>) -> Start {
    let rt = st.runtime_services();
    let refused = menu_next(rt);
    if refused {
        let _ = write_menu_next(rt, false);
    }
    let first = refused || crate::setup::menu_always();
    let start = start_for(boot_device(st.boot_services()), first, QUIET_EVERYWHERE);
    let quiet = start == Start::Quiet;
    QUIET.store(quiet, Ordering::Relaxed);
    set_quiet(quiet);
    start
}

/// Whether this boot started quietly.
pub fn started_quiet() -> bool {
    QUIET.load(Ordering::Relaxed)
}

fn is_setup(key: Key) -> bool {
    matches!(key, Key::Printable(c) if matches!(char::from(c), 'k' | 'K'))
}

/// Whether a key asked for the menu during a quiet boot.
pub fn asked() -> bool {
    ASKED.load(Ordering::Relaxed)
}

/// The menu has been left: keys belong to the checks from here on.
pub fn menu_left() {
    LEFT.store(true, Ordering::Relaxed);
}

/// Read one key from the buffer while the checks run. K asks for kernel
/// setup; on a quiet boot any other key asks for the menu. Called as each
/// stage changes, so a key pressed at any time, before the loader started
/// too, is seen within a stage. Before the menu has run on a boot that shows
/// it, the keys are left for the menu.
pub fn watch() {
    let menu = started_quiet() && !asked();
    if !menu && !(LEFT.load(Ordering::Relaxed) && !crate::setup::asked()) {
        return;
    }
    let ptr = get_boot_services();
    if ptr.is_null() {
        return;
    }
    // SAFETY: the logger keeps the firmware boot services table, non-null
    // (checked above) and valid until ExitBootServices, which runs after the
    // last stage that calls this.
    let bs: &BootServices = unsafe { &*ptr };
    let Ok(handle) = bs.get_handle_for_protocol::<Input>() else { return };
    let Ok(mut input) = bs.open_protocol_exclusive::<Input>(handle) else { return };
    let Ok(Some(key)) = input.read_key() else { return };
    if is_setup(key) {
        crate::setup::ask();
    } else if menu {
        ASKED.store(true, Ordering::Relaxed);
        draw_log_card();
    }
}
