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

//! Changing the resolution after the display came up: the sizes the GOP in
//! use offers, and setting one of them. The mode is latched again, so the
//! screens and the hand-off to the kernel follow it.

use core::sync::atomic::{AtomicU32, Ordering};
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::table::boot::{ScopedProtocol, SearchType};
use uefi::Identify;

use super::handle::chosen;
use super::latch::latch_current_mode;
use super::offered::offered_modes;
use super::state::{get_dimensions, is_initialized};

/// The size the display came up with, width in the high half: the native
/// one when the panel said it (try_init.rs).
static FIRST: AtomicU32 = AtomicU32::new(0);

/// Remember the size the display came up with.
pub(crate) fn note_first() {
    let (w, h) = get_dimensions();
    FIRST.store((w << 16) | (h & 0xFFFF), Ordering::Relaxed);
}

/// The native size, (0, 0) when there is no display.
pub fn native() -> (u32, u32) {
    let v = FIRST.load(Ordering::Relaxed);
    (v >> 16, v & 0xFFFF)
}

fn open(bs: &BootServices) -> Option<ScopedProtocol<'_, GraphicsOutput>> {
    let handles = bs.locate_handle_buffer(SearchType::ByProtocol(&GraphicsOutput::GUID)).ok()?;
    let handle = handles.get(chosen()).or(handles.first()).copied()?;
    bs.open_protocol_exclusive::<GraphicsOutput>(handle).ok()
}

/// Whether the GOP in use offers each of `sizes` as a mode it can draw in.
pub fn offers<const N: usize>(bs: &BootServices, sizes: [(u32, u32); N]) -> [bool; N] {
    let Some(gop) = open(bs).filter(|_| is_initialized()) else {
        return [false; N];
    };
    let modes = offered_modes(&gop);
    sizes.map(|s| modes.offered.iter().any(|m| (m.width, m.height) == s))
}

/// Set the mode of `size`. False, with the mode before it latched again,
/// when the firmware does not take it.
pub fn set(bs: &BootServices, size: (u32, u32)) -> bool {
    if !is_initialized() || get_dimensions() == size {
        return is_initialized();
    }
    let before = get_dimensions();
    let Some(mut gop) = open(bs) else { return false };
    if set_on(&mut gop, size) {
        return true;
    }
    let _ = set_on(&mut gop, before) || latch_current_mode(&mut gop);
    false
}

fn set_on(gop: &mut GraphicsOutput, size: (u32, u32)) -> bool {
    let modes = offered_modes(gop);
    let Some(m) = modes.offered.iter().find(|m| (m.width, m.height) == size) else {
        return false;
    };
    let Ok(mode) = gop.query_mode(m.index) else { return false };
    gop.set_mode(&mode).is_ok() && latch_current_mode(gop) && get_dimensions() == size
}
