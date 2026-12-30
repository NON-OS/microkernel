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

//!
//! A notice band across the top of the framebuffer, for a boot that stops on
//! purpose and must say why on the panel: the on-screen log is off by default
//! and a machine may have no serial console, so this is the one line a person
//! is sure to see. No allocation, no locks, every pixel write bounds-checked.
//!

use super::draw::{fill_rect, scale, scroll_up};
use super::panic_screen::draw_text;
use super::render::{line_height, whole_rows};
use super::screen::screen;
use crate::kernel_core::init::framebuffer::KernelFramebuffer;

const TOP: u32 = 20;
const PITCH: u32 = 28;
const BAND_COLOR: u32 = 0x0024_2C48;
const TITLE_COLOR: u32 = 0x00FF_E08A;
const TEXT_COLOR: u32 = 0x00FF_FFFF;
const BLANK: u32 = 0x0000_0000;

/// The last line of a notice the boot stops at: nothing past it reads a key
/// or restarts the machine, so the power button is the one way on.
pub const HOLD_POWER: &[u8] =
    b"Nothing here answers a key: hold the power button until the computer turns off.";

/// Show `title` and up to four `lines` with the power button named under
/// them, then stop this CPU for good.
pub fn stop_at_notice(title: &[u8], lines: &[&[u8]]) -> ! {
    let mut all: [&[u8]; 5] = [HOLD_POWER; 5];
    let n = lines.len().min(4);
    all[..n].copy_from_slice(&lines[..n]);
    show_notice(title, &all[..=n]);
    crate::arch::halt_loop()
}

pub fn show_notice(title: &[u8], lines: &[&[u8]]) {
    let Some(fb) = screen() else {
        return;
    };
    let fb = &fb;
    let s = scale(fb);
    let (top, pitch) = (TOP * s, PITCH * s);
    let band = (top * 2 + pitch * (lines.len() as u32 + 1)).min(fb.height);
    // Over a console log (the panel console of a NONOS loader, or the boot
    // log of a bring-up build) the band goes at the foot and the log stays:
    // with no serial in reach, the lines before the stop say why. Else the
    // band goes at the head and the rest goes blank, since a stopped boot
    // left under the loader "Starting" would say two things at once.
    let at = if keeps_log() { room(fb, band) } else { 0 };
    fill_rect(fb, 0, at, fb.width, band, BAND_COLOR);
    if at == 0 {
        fill_rect(fb, 0, band, fb.width, fb.height - band, BLANK);
    }
    draw_text(fb, 24 * s, at + top, title, TITLE_COLOR);
    for (i, line) in lines.iter().enumerate() {
        draw_text(fb, 24 * s, at + top + pitch * (i as u32 + 1), line, TEXT_COLOR);
    }
    if at != 0 {
        return;
    }
    // A line logged after the notice goes under its band, never over it.
    let under = band.saturating_add(pitch / 2);
    super::state::MIN_LOG_Y.store(under, core::sync::atomic::Ordering::Relaxed);
    super::state::LOG_Y.store(under, core::sync::atomic::Ordering::Relaxed);
}

/// Whether a console log is on the panel, which the notice must not wipe.
fn keeps_log() -> bool {
    #[cfg(target_arch = "aarch64")]
    if crate::arch::aarch64::boot::panel_rows::rows().is_some() {
        return true;
    }
    super::on_screen()
}

/// Make the foot of the panel free for a band `band` high: the log moves up
/// by whole rows until its last line ends above the band, and both consoles
/// stop drawing, so the lines that say why the boot stopped stay in sight.
/// The row where the band starts.
fn room(fb: &KernelFramebuffer, band: u32) -> u32 {
    let floor = fb.height - band;
    if let Some((top, next, unit)) = extent(fb) {
        if next > floor && unit != 0 && next > top {
            let shift = (next - floor).div_ceil(unit).saturating_mul(unit).min(next - top);
            scroll_up(fb, top, shift);
        }
    }
    super::disable_display();
    #[cfg(target_arch = "aarch64")]
    crate::arch::aarch64::boot::panel_rows::release();
    floor
}

/// The top of the log region, the row after its last line, and the whole-row
/// unit a move keeps lines whole by: the boot log once it is on screen, else
/// the panel console of a NONOS loader.
fn extent(fb: &KernelFramebuffer) -> Option<(u32, u32, u32)> {
    use super::state::{BAND_PITCH, LOG_Y, MIN_LOG_Y};
    use core::sync::atomic::Ordering::Relaxed;
    if super::has_screen() {
        let unit = whole_rows(line_height(fb), BAND_PITCH.load(Relaxed));
        return Some((MIN_LOG_Y.load(Relaxed), LOG_Y.load(Relaxed), unit));
    }
    #[cfg(target_arch = "aarch64")]
    if let Some((top, next, pitch)) = crate::arch::aarch64::boot::panel_rows::rows() {
        return Some((top, next, pitch));
    }
    None
}
