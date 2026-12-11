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

//! Boot log setup: `init_after_fb` sets the log start row and enables the
//! on-screen log only in `NONOS_FBCONSOLE=1` builds, and `on_screen` reports
//! whether it is drawn.

use super::state::{BAND_PITCH, DISPLAY_ENABLED, HAS_SCREEN, LOG_Y, MIN_LOG_Y};
use core::sync::atomic::Ordering;

const TOP: u32 = 24;

// The on-screen kernel text console stays off by design: the bootloader
// leaves its verified-boot splash in the framebuffer and the compositor
// paints the desktop over it. NONOS_FBCONSOLE=1 at build time flips it on
// for hardware bring-up, where the panel is the only console there is and
// every kernel milestone must be readable there.
const FBCONSOLE: Option<&'static str> = option_env!("NONOS_FBCONSOLE");

pub fn init_after_fb(_cursor_y: u32) {
    let on = matches!(FBCONSOLE, Some("1"));
    // Said while the panel console still has the screen, so it draws it.
    crate::sys::serial::println(if on {
        b"[fbconsole] on-screen log enabled (bring-up build)"
    } else {
        b"[fbconsole] on-screen log disabled; serial only"
    });
    DISPLAY_ENABLED.store(on, Ordering::Release);
    // Whether the kernel framebuffer is mapped yet, asked as a yes or no and
    // not of the draw gate: nothing is drawn here, so no draw is counted.
    if crate::kernel_core::init::framebuffer::is_mapped() {
        take_screen();
    }
}

/// The log takes the panel: called once the kernel framebuffer is mapped
/// (and from init_after_fb when it already is). Until then the panel console
/// of a NONOS loader keeps drawing every line, so none is lost between the
/// two; from here the log starts under what it drew.
pub fn take_screen() {
    if !DISPLAY_ENABLED.load(Ordering::Acquire) || HAS_SCREEN.load(Ordering::Acquire) {
        return;
    }
    let (band, next, pitch) = start_rows();
    LOG_Y.store(next, Ordering::SeqCst);
    MIN_LOG_Y.store(band, Ordering::SeqCst);
    BAND_PITCH.store(pitch, Ordering::SeqCst);
    HAS_SCREEN.store(true, Ordering::Release);
}

/// Whether the log draws on the panel now; until it does, the panel console
/// of a NONOS loader keeps the screen.
pub fn has_screen() -> bool {
    on_screen() && HAS_SCREEN.load(Ordering::Acquire)
}

/// Whether the boot log is being drawn on the framebuffer: only in a
/// NONOS_FBCONSOLE=1 bring-up build, and not once the display was handed on.
pub fn on_screen() -> bool {
    DISPLAY_ENABLED.load(Ordering::Acquire)
}

pub fn disable_display() {
    DISPLAY_ENABLED.store(false, Ordering::Release);
}

/// The top the log keeps, the row it starts on, and the row pitch of what
/// is drawn above it (0 for none): under the loader lines and whatever the
/// panel console drew there (aarch64), else the top.
fn start_rows() -> (u32, u32, u32) {
    #[cfg(target_arch = "aarch64")]
    if let Some((band, next, pitch)) = crate::arch::aarch64::boot::panel_rows::rows() {
        let band = band.max(TOP);
        return (band, next.max(band), pitch);
    }
    (TOP, TOP, 0)
}
