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

use uefi::prelude::*;

use super::entries::{Pick, ENTRIES};
use super::input::poll;
use super::intro::intro;
use super::keys::{apply, default_index};
use super::mirror::mirror;
use super::nav::Nav;
use super::render::render;
use super::state::{Dirty, Frame};
use crate::boot_entry::{dma_consent, write_dma_consent, write_look};
use crate::display::gop::is_initialized;
use crate::display::look::toggle;
use crate::display::term::serial::PRESENT;
use crate::menu::MenuAction;
use crate::{loader::file::boot_device, security::SecurityContext};

const TIMEOUT_S: u32 = 10;
const TICK_US: usize = 50_000;
const TICKS_PER_S: u32 = 20;

/// What a boot that shows no menu does: the default entry.
pub fn default_action() -> MenuAction {
    match ENTRIES[default_index()].action {
        Pick::Run(action) => action,
        Pick::DeviceMemory => MenuAction::Boot(crate::menu::SecurityMode::Standard),
    }
}

/*
 * With no display the menu still runs when the serial mirror has a port:
 * a machine without GOP, or one watched over a serial cable, gets the same
 * menu, countdown and keys (firmware ConIn includes the serial terminal).
 */
pub fn run(st: &mut SystemTable<Boot>, sec: &SecurityContext) -> MenuAction {
    let gop = is_initialized();
    if !gop && !PRESENT {
        return MenuAction::Timeout;
    }
    let default = default_index();
    let consent = dma_consent(st.runtime_services());
    let mut f = Frame::new(default, TIMEOUT_S, sec, boot_device(st.boot_services()), consent);
    if gop {
        render(&f, Dirty::All);
    }
    if f.intro && gop {
        intro(st.boot_services());
    }
    f.intro = false;
    let (mut ticks, mut counting, mut dirty) = (0u32, true, Some(Dirty::All));
    loop {
        if counting {
            let left = TIMEOUT_S.saturating_sub(ticks / TICKS_PER_S);
            if left == 0 {
                if let Pick::Run(action) = ENTRIES[default].action {
                    return action;
                }
            }
            if left != f.remaining_s {
                f.remaining_s = left;
                dirty = dirty.or(Some(Dirty::Timer));
            }
        }
        if let Some(d) = dirty.take() {
            if gop {
                render(&f, d);
            }
            if d != Dirty::Timer || f.remaining_s == 0 {
                mirror(&f);
            }
        }
        let before = f.sel;
        let nav = poll(st.boot_services());
        match apply(nav, &mut f.sel) {
            Some(Pick::Run(action)) => return action,
            /*
             * Switched here, in the loader, before any kernel runs: the
             * setting is that of the person, said with the keyboard at the boot
             * menu. It is kept only if the firmware kept it; what the menu
             * shows is read back, not assumed.
             */
            Some(Pick::DeviceMemory) => {
                let rt = st.runtime_services();
                let _ = write_dma_consent(rt, !f.dma_consent);
                f.dma_consent = dma_consent(rt);
                dirty = Some(Dirty::All);
            }
            None => {}
        }
        if let Nav::Detail = nav {
            f.detail = !f.detail;
            dirty = dirty.or(Some(Dirty::Selection));
        }
        /* The look belongs to the person too: kept if the firmware keeps it. */
        if let Nav::Look(bit) = nav {
            let _ = write_look(st.runtime_services(), toggle(bit));
            dirty = Some(Dirty::All);
        }
        if counting && !matches!(nav, Nav::None) {
            counting = false;
            f.remaining_s = 0;
            dirty = dirty.or(Some(Dirty::Timer));
        }
        if !matches!(dirty, Some(Dirty::All)) && f.sel != before {
            dirty = Some(Dirty::Selection);
        }
        st.boot_services().stall(TICK_US);
        ticks += 1;
    }
}
