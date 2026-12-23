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

//! The boot menu of the loader but for the files that read the firmware
//! (input, run, watch), with its frame filled here.

#[path = "../../../nonos-bootloader/src/bootmenu/entries.rs"]
mod entries;
#[path = "../../../nonos-bootloader/src/bootmenu/keys.rs"]
mod keys;
#[path = "../../../nonos-bootloader/src/bootmenu/model.rs"]
mod model;
#[path = "../../../nonos-bootloader/src/bootmenu/nav.rs"]
mod nav;
#[path = "../../../nonos-bootloader/src/bootmenu/ready.rs"]
mod ready;
#[path = "../../../nonos-bootloader/src/bootmenu/render.rs"]
mod render;
#[path = "../../../nonos-bootloader/src/bootmenu/start_rule.rs"]
pub mod start_rule;
#[allow(dead_code)]
#[path = "../../../nonos-bootloader/src/bootmenu/state.rs"]
mod state;

use core::sync::atomic::{AtomicBool, Ordering};

use crate::loader::file::BootDevice;
use crate::security::SecurityContext;

pub use nav::Nav;
pub use state::Held;

pub const ENTRY_COUNT: usize = entries::ENTRIES.len();

/// Whether a key asked for the menu on a quiet boot (bootmenu/watch.rs).
static ASKED: AtomicBool = AtomicBool::new(false);

pub fn asked() -> bool {
    ASKED.load(Ordering::Relaxed)
}

pub fn ask(on: bool) {
    ASKED.store(on, Ordering::Relaxed);
}

/// What the menu shows, as the loop of the loader keeps it.
#[derive(Clone, Copy)]
pub struct Shows {
    pub sel: usize,
    pub left: u32,
    pub setup: Held,
    pub detail: bool,
}

pub fn opening() -> Shows {
    Shows {
        sel: keys::default_index(),
        left: 10,
        setup: Held { dma_consent: false, raised: false, no_floor: false, keeps_nothing: false },
        detail: false,
    }
}

fn frame(sec: &SecurityContext, s: Shows) -> state::Frame<'_> {
    let mut f = state::Frame::new(keys::default_index(), 10, sec, BootDevice::UsbStick, s.setup);
    (f.sel, f.remaining_s, f.detail) = (s.sel, s.left, s.detail);
    f
}

/// The menu on the display.
pub fn paint(sec: &SecurityContext, s: Shows) {
    render::render(&frame(sec, s));
}

/// The menu as lines.
pub fn write(sec: &SecurityContext, s: Shows) {
    render::write(&frame(sec, s));
}

/// The entry `key` leads to from `selected`, and whether it starts it.
pub fn navigate(selected: usize, key: Nav) -> Option<(usize, bool)> {
    entries::ENTRIES.get(selected)?;
    let mut next = selected;
    let starts = keys::apply(key, &mut next).is_some();
    Some((next, starts))
}
