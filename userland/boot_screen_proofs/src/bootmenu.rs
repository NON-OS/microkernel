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

//! The boot menu, the files of the loader itself but for the three that wait on the
//! firmware (input, intro, run). `paint` draws one whole frame as run does
//! after the opening.

#[path = "../../../nonos-bootloader/src/bootmenu/about.rs"]
mod about;

#[path = "../../../nonos-bootloader/src/bootmenu/brand.rs"]
mod brand;

#[path = "../../../nonos-bootloader/src/bootmenu/colors.rs"]
mod colors;

#[path = "../../../nonos-bootloader/src/bootmenu/entries.rs"]
mod entries;

#[path = "../../../nonos-bootloader/src/bootmenu/footer.rs"]
mod footer;

#[path = "../../../nonos-bootloader/src/bootmenu/keys.rs"]
mod keys;

#[path = "../../../nonos-bootloader/src/bootmenu/layout.rs"]
mod layout;

#[path = "../../../nonos-bootloader/src/bootmenu/list.rs"]
mod list;

#[path = "../../../nonos-bootloader/src/bootmenu/nav.rs"]
mod nav;

#[path = "../../../nonos-bootloader/src/bootmenu/platform.rs"]
mod platform;

#[path = "../../../nonos-bootloader/src/bootmenu/ready.rs"]
mod ready;

#[path = "../../../nonos-bootloader/src/bootmenu/render.rs"]
mod render;

#[path = "../../../nonos-bootloader/src/bootmenu/state.rs"]
mod state;

#[path = "../../../nonos-bootloader/src/bootmenu/start_rule.rs"]
pub mod start_rule;

use crate::loader::file::BootDevice;
use crate::security::SecurityContext;

/// How many lines the menu holds.
pub const ENTRY_COUNT: usize = entries::ENTRIES.len();

/// The line a hands-off boot lands on.
pub fn default_entry() -> usize {
    keys::default_index()
}

/// The line selected after one press of Down (or Up, `down` false) on `sel`.
pub fn step(sel: usize, down: bool) -> usize {
    let mut s = sel;
    let nav = if down { nav::Nav::Down } else { nav::Nav::Up };
    let _ = keys::apply(nav, &mut s);
    s
}

/// One whole frame of the menu, as run draws it once the opening is over:
/// `sel` selected, `remaining_s` left on a countdown of `total_s`, the DMA
/// consent as `dma` holds it. Returns the row the footer starts on.
pub fn paint_dma(
    sel: usize,
    remaining_s: u32,
    total_s: u32,
    sec: &SecurityContext,
    dma: bool,
) -> u32 {
    let mut f = state::Frame::new(default_entry(), total_s, sec, BootDevice::UsbStick, dma);
    f.sel = sel;
    f.remaining_s = remaining_s;
    f.intro = false;
    render::render(&f, state::Dirty::All);
    layout::layout().footer_y
}

/// [`paint_dma`] from a stated boot device, with no DMA consent set.
pub fn paint(
    sel: usize,
    remaining_s: u32,
    total_s: u32,
    sec: &SecurityContext,
    boot: BootDevice,
) -> u32 {
    let mut f = state::Frame::new(default_entry(), total_s, sec, boot, false);
    f.sel = sel;
    f.remaining_s = remaining_s;
    f.intro = false;
    render::render(&f, state::Dirty::All);
    layout::layout().footer_y
}

#[path = "menu_update.rs"]
mod update;
pub use update::{navigate, paint_initial, paint_updates, Nav};
