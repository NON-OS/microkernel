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

//! The strip on the screen: drawn, blanked, kept clear of a present, and
//! wiped when a GPU driver takes the screen.

use core::sync::atomic::Ordering::SeqCst;

use super::describe::describe;
use super::driver_band::{carries, changed};
use super::lifecycle::void;
use super::state::{Asks, Pending, Verdict, ASKING, ASKS};
use crate::kernel_core::init::framebuffer;
use crate::security::workbench::strip::{self, Line};

/// Shown first: drawn now on the console, or, once a GPU driver holds the
/// screen, made ready for its next hand-out when it can carry the line. A
/// line the screen cannot show whole is not shown cut: the person would
/// approve words they never read.
pub(super) fn first_show(line: &Line, p: &Pending) -> bool {
    changed();
    let Some(fb) = framebuffer::drawable() else {
        return carries(line);
    };
    if !line.fits(&fb) {
        return false;
    }
    strip::draw(&fb, line, p.code, p.entry);
    true
}

pub(super) fn redraw(p: &Pending) {
    changed();
    if let Some(fb) = framebuffer::drawable() {
        strip::draw(&fb, &describe(p), p.code, p.entry);
    }
}

pub(super) fn blank(asks: &mut Asks) {
    changed();
    if let Some(fb) = framebuffer::drawable() {
        strip::erase(&fb);
    }
    asks.restore = true;
}

/// The rows a present must leave alone, from this row down, while a code is
/// shown; and whether the next present of the compositor should draw the
/// rows of the strip again, now that none is.
pub(crate) fn band(fb: &framebuffer::KernelFramebuffer) -> (Option<u32>, bool) {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    if ASKING.load(SeqCst) {
        return (Some(strip::top(fb)), false);
    }
    let restore = asks.restore;
    asks.restore = false;
    (None, restore)
}

/// The first row of the strip on `fb`, shown or not.
pub(crate) fn strip_top(fb: &framebuffer::KernelFramebuffer) -> u32 {
    strip::top(fb)
}

/// After a present that wrote rows `from..to`: if a code came to be shown
/// while it ran, the strip is drawn again over whatever the present left.
pub fn after_present(from: u32, to: u32) {
    let asks = crate::smp::lock_responsive(&ASKS);
    let Some(p) = asks.pending.as_ref() else { return };
    if !matches!(p.verdict, Verdict::Asking) {
        return;
    }
    if let Some(fb) = framebuffer::drawable() {
        if to > strip::top(&fb) && from < fb.height {
            strip::draw(&fb, &describe(p), p.code, p.entry);
        }
    }
}

/// A GPU driver is taking the screen: called once the console has stopped
/// and the draws under way have ended, before the driver is granted
/// anything. The ask is void and the rows of the strip are blanked, so the
/// driver finds no code in the memory it is given.
pub(crate) fn screen_taken(fb: &framebuffer::KernelFramebuffer) {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    let shown = matches!(asks.pending.as_ref().map(|p| p.verdict), Some(Verdict::Asking));
    void(&mut asks);
    if shown {
        strip::erase(fb);
    }
}
