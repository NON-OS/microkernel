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
//! The consent strip of the kernel over what output 0 shows, once the claim
//! of this driver took the scanout (`mk_consent_band`). The kernel paints
//! the rows; this driver keeps the ones last handed, writes them into the
//! surface of output 0, and lays them again over every flush that reaches
//! them, so no frame of the compositor covers a code. When the ask ends the
//! rows are loaded from the shadow again. The rows reach no other process.

use alloc::vec::Vec;

use nonos_gfx_serve::Shadow;
use nonos_gfx_wire::Rect;
use nonos_libc::{mk_consent_band, CONSENT_BAND_AGAIN, CONSENT_BAND_CLEAR, CONSENT_BAND_SHOW};

use super::gpu::Gpu;
use super::plug::Plug;

/// The tallest band the kernel paints: 76 rows at twice the font size.
const ROWS_MAX: usize = 152;
const OUTPUT: u16 = 0;

/// The rows last handed, for a screen `width` by `height`.
pub struct Kept {
    pub top: u32,
    pub width: u32,
    pub height: u32,
    /// Shown now; false once the ask ended or before the first rows.
    pub shown: bool,
    pub px: Vec<u32>,
}

impl Kept {
    pub fn rect(&self) -> Rect {
        Rect { x: 0, y: self.top, width: self.width, height: self.height - self.top }
    }
}

impl Gpu {
    /// Asked at each turn of the serve loop, a frame in the inbox or not.
    pub fn band_turn(&mut self, shadow: &Shadow) {
        let Some(h) = self.head(OUTPUT).filter(|h| h.plug == Plug::In) else { return };
        let (w, ht) = (h.shown.width, h.shown.height);
        let same = self.band.as_ref().is_some_and(|k| (k.width, k.height) == (w, ht));
        if !same {
            let mut px = Vec::new();
            let n = w as usize * ROWS_MAX;
            if px.try_reserve_exact(n).is_err() {
                return;
            }
            px.resize(n, 0);
            self.band = Some(Kept { top: ht, width: w, height: ht, shown: false, px });
        }
        let Some(k) = self.band.as_mut() else { return };
        let flags = if same { 0 } else { CONSENT_BAND_AGAIN };
        let len = (k.px.len() * 4) as u64;
        let r = mk_consent_band(w.into(), ht.into(), flags, k.px.as_mut_ptr().cast(), len);
        let Ok(top) = u32::try_from(r & 0xffff_ffff) else { return };
        if r <= 0 || top >= ht {
            return;
        }
        k.top = top;
        let cleared = match r >> 32 {
            CONSENT_BAND_SHOW => {
                k.shown = true;
                None
            }
            CONSENT_BAND_CLEAR if k.shown => {
                k.shown = false;
                Some(k.rect())
            }
            _ => return,
        };
        let Some(rect) = cleared else {
            let _ = self.lay_band(&[]);
            return;
        };
        if let Some(h) = self.head(OUTPUT) {
            let _ = self.load(&h.shown, &[rect], shadow);
            let _ = self.flush_rects(&h.shown, &[rect]);
        }
    }

    /// The kept rows written over output 0 when shown, and sent and flushed
    /// with `rects`, which a flush just loaded from the shadow.
    pub fn lay_band(&self, rects: &[Rect]) -> Option<Rect> {
        let k = self.band.as_ref().filter(|k| k.shown)?;
        let s = &self.head(OUTPUT)?.shown;
        let reaches =
            rects.is_empty() || rects.iter().any(|r| r.y.saturating_add(r.height) > k.top);
        let rows = (k.height - k.top) as usize;
        let words = rows.checked_mul(k.width as usize)?;
        let at = (k.top as usize).checked_mul(k.width as usize)?.checked_mul(4)?;
        if !reaches || (k.width, k.height) != (s.width, s.height) || words > k.px.len() {
            return None;
        }
        if at.checked_add(words * 4)? > s.bytes() {
            return None;
        }
        // SAFETY: the surface DMA is mapped, s.bytes() long, while the surface
        // belongs to this driver; the rows from `at` lie inside it (checked above),
        // and px holds `words` words.
        unsafe {
            let dst = (s.map.user_va as *mut u8).add(at);
            core::ptr::copy_nonoverlapping(k.px.as_ptr().cast::<u8>(), dst, words * 4);
        }
        let rect = k.rect();
        self.send(s, &[rect]).ok()?;
        self.flush_rects(s, &[rect]).ok()?;
        Some(rect)
    }
}
