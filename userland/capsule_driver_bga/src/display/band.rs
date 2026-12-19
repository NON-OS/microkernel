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

//! The consent strip of the kernel over the screen, once the claim of this
//! driver took the scanout (`mk_consent_band`). The kernel paints the rows;
//! this driver keeps the ones last handed and writes them into video
//! memory. Frames are cut at the strip while it shows (`Strip::clip`), as
//! video memory is the scanout and a frame copied whole would cover a code.
//! When the ask ends the rows are copied from the shadow again. The rows
//! reach no other process.

use alloc::vec::Vec;

use nonos_gfx_serve::band::{answer, Heed, Strip};
use nonos_gfx_serve::Shadow;
use nonos_libc::{mk_consent_band, CONSENT_BAND_AGAIN};

use super::bga::Bga;

/// The strip last handed and its rows, `Strip::words_for` the width.
pub struct Kept {
    pub strip: Strip,
    pub px: Vec<u32>,
}

impl Bga {
    /// Asked at each turn of the serve loop, a frame in the inbox or not.
    pub fn band_turn(&mut self, shadow: &Shadow) {
        let (w, h) = (self.mode.width, self.mode.height);
        let same = self.band.as_ref().is_some_and(|k| (k.strip.width, k.strip.height) == (w, h));
        if !same {
            let mut px = Vec::new();
            let n = Strip::words_for(w);
            if px.try_reserve_exact(n).is_err() {
                return;
            }
            px.resize(n, 0);
            self.band = Some(Kept { strip: Strip::new(w, h), px });
        }
        let Some(k) = self.band.as_mut() else { return };
        let flags = if same { 0 } else { CONSENT_BAND_AGAIN };
        let len = (k.px.len() * 4) as u64;
        let r = mk_consent_band(w.into(), h.into(), flags, k.px.as_mut_ptr().cast(), len);
        match k.strip.heed(answer(r, h)) {
            Heed::Nothing => {}
            Heed::Lay => self.lay_band(),
            Heed::Restore(rect) => self.copy(&[rect], shadow),
        }
    }

    /// The strip as it lies on the mode shown, or None when it shows
    /// nothing there (a mode set since it was handed included).
    pub fn strip(&self) -> Option<Strip> {
        let st = self.band.as_ref()?.strip;
        let on = st.shown && (st.width, st.height) == (self.mode.width, self.mode.height);
        on.then_some(st)
    }

    fn lay_band(&self) {
        let (Some(st), Some(k)) = (self.strip(), self.band.as_ref()) else { return };
        let (width, stride) = (st.width as usize, self.mode.stride as usize);
        if st.words() > k.px.len() || stride < width * 4 {
            return;
        }
        for (i, row) in k.px.chunks_exact(width).take(st.rect().height as usize).enumerate() {
            let Some(at) = (st.top as usize + i).checked_mul(stride) else { return };
            if at.checked_add(width * 4).is_none_or(|end| end > self.vram_len) {
                return;
            }
            let dst = self.vram as *mut u32;
            for (x, &v) in row.iter().enumerate() {
                // SAFETY: video memory stays mapped, `vram_len` long, while the
                // driver serves; this row ends inside it (checked above), and
                // the mapping and every stride DISPI reports are 4-aligned.
                unsafe { core::ptr::write_volatile(dst.add(at / 4 + x), v.to_le()) };
            }
        }
        (self.fence)();
    }
}
