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

use nonos_gfx_serve::band::{answer, Heed, Strip};
use nonos_gfx_serve::Shadow;
use nonos_gfx_wire::Rect;
use nonos_libc::{mk_consent_band, CONSENT_BAND_AGAIN};

use super::gpu::Gpu;
use super::plug::Plug;

const OUTPUT: u16 = 0;

/// The strip last handed and its rows, `Strip::words_for` the width.
pub struct Kept {
    pub strip: Strip,
    pub px: Vec<u32>,
}

impl Gpu {
    /// Asked at each turn of the serve loop, a frame in the inbox or not.
    pub fn band_turn(&mut self, shadow: &Shadow) {
        let Some(h) = self.head(OUTPUT).filter(|h| h.plug == Plug::In) else { return };
        let (w, ht) = (h.shown.width, h.shown.height);
        let same = self.band.as_ref().is_some_and(|k| (k.strip.width, k.strip.height) == (w, ht));
        if !same {
            let mut px = Vec::new();
            let n = Strip::words_for(w);
            if px.try_reserve_exact(n).is_err() {
                return;
            }
            px.resize(n, 0);
            self.band = Some(Kept { strip: Strip::new(w, ht), px });
        }
        let Some(k) = self.band.as_mut() else { return };
        let flags = if same { 0 } else { CONSENT_BAND_AGAIN };
        let len = (k.px.len() * 4) as u64;
        let r = mk_consent_band(w.into(), ht.into(), flags, k.px.as_mut_ptr().cast(), len);
        match k.strip.heed(answer(r, ht)) {
            Heed::Nothing => {}
            Heed::Lay => _ = self.lay_band(None),
            Heed::Restore(rect) => {
                if let Some(h) = self.head(OUTPUT) {
                    let _ = self.load(&h.shown, &[rect], shadow);
                    let _ = self.flush_rects(&h.shown, &[rect]);
                }
            }
        }
    }

    /// The kept rows written over output 0 when shown and, with `rects` a
    /// flush just loaded from the shadow, when they reach it; then sent and
    /// flushed.
    pub fn lay_band(&self, rects: Option<&[Rect]>) -> Option<Rect> {
        let k = self.band.as_ref().filter(|k| k.strip.shown)?;
        let s = &self.head(OUTPUT)?.shown;
        let st = &k.strip;
        let words = st.words();
        let at = (st.top as usize).checked_mul(st.width as usize)?.checked_mul(4)?;
        if !rects.is_none_or(|r| st.reached(r)) || (st.width, st.height) != (s.width, s.height) {
            return None;
        }
        if words > k.px.len() || at.checked_add(words * 4)? > s.bytes() {
            return None;
        }
        // SAFETY: the surface DMA is mapped, s.bytes() long, while the surface
        // belongs to this driver; the rows from `at` lie inside it (checked above),
        // and px holds `words` words.
        unsafe {
            let dst = (s.map.user_va as *mut u8).add(at);
            core::ptr::copy_nonoverlapping(k.px.as_ptr().cast::<u8>(), dst, words * 4);
        }
        let rect = st.rect();
        self.send(s, &[rect]).ok()?;
        self.flush_rects(s, &[rect]).ok()?;
        Some(rect)
    }
}
