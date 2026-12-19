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
//! The strip once a GPU driver holds the screen. The console draws nothing
//! then (framebuffer::drawable), so the band is painted into rows the
//! kernel owns and handed to the one process holding the scanout claim,
//! which lays them over its picture. That driver learns the code, as the
//! keyboard drivers learn each digit typed; no other process does, the
//! compositor included, since its frames reach the screen through the
//! driver. A driver that stops asking hides the band: the ask then lapses
//! unanswered and nothing is approved.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

use super::describe::describe;
use super::state::{Verdict, ASKS};
use crate::kernel_core::init::framebuffer::{self, hidpi::scale_for};
use crate::security::workbench::strip::{self, Line, Rows};

/// What the driver holding the screen is to do with the band rows.
pub(crate) enum Band {
    /// Nothing new since the last hand-out.
    Unchanged,
    /// Show `px`, rows of the screen width, from row `top` to the bottom.
    Show { top: u32, px: Vec<u32> },
    /// The ask ended: draw rows `top` down from its own picture again.
    Clear { top: u32 },
}

/// Moved on whenever what the band shows changes.
static SHOWN: AtomicU64 = AtomicU64::new(1);
/// The value of SHOWN last handed out, 0 for none.
static HANDED: AtomicU64 = AtomicU64::new(0);
/// The screen the holder last said it shows, width high and height low.
static SCREEN: AtomicU64 = AtomicU64::new(0);

pub(super) fn changed() {
    SHOWN.fetch_add(1, SeqCst);
}

/// Whether the driver holding the screen can carry `line`: it has said
/// what it shows, and the line fits that whole.
pub(super) fn carries(line: &Line) -> bool {
    let screen = SCREEN.load(SeqCst);
    let (w, h) = ((screen >> 32) as u32, screen as u32);
    framebuffer::surrendered() && w != 0 && line.fits_width(w, scale_for(w, h))
}

/// The band for a screen of `width` by `height`, asked by the holder of
/// the scanout. `again` hands it even when unchanged, after a frame that
/// may have covered its rows. None when its rows cannot be allocated.
pub(crate) fn hand(width: u32, height: u32, again: bool) -> Option<Band> {
    SCREEN.store((u64::from(width) << 32) | u64::from(height), SeqCst);
    let (top, rows) = strip::band_of(width, height);
    let now = SHOWN.load(SeqCst);
    let mut asks = crate::smp::lock_responsive(&ASKS);
    let asking = asks.pending.as_ref().filter(|p| matches!(p.verdict, Verdict::Asking));
    let Some((line, code, entry)) = asking.map(|p| (describe(p), p.code, p.entry)) else {
        let was = core::mem::replace(&mut asks.handed, false);
        return Some(if was { Band::Clear { top } } else { Band::Unchanged });
    };
    asks.handed = true;
    drop(asks);
    let s = scale_for(width, height);
    // A line this screen cannot show whole is not shown cut: the ask lapses.
    if (!again && HANDED.load(SeqCst) == now) || !line.fits_width(width, s) {
        return Some(Band::Unchanged);
    }
    let n = (width as usize).checked_mul(rows as usize)?;
    let mut px = Vec::new();
    px.try_reserve_exact(n).ok()?;
    px.resize(n, 0);
    strip::draw_rows(&mut Rows::new(&mut px, width, s), rows, &line, code, entry);
    HANDED.store(now, SeqCst);
    Some(Band::Show { top, px })
}
