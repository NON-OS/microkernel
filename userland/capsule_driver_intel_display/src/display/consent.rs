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
//! The consent strip of the kernel on output 0, once the claim of this
//! driver took the scanout (`mk_consent_band`). The capsule asks for the
//! rows at each turn of its loop; they are kept here and laid only into
//! the back surface, before the flip that shows it and into the new back
//! after it (wire.rs flush), so a code never tears in and no frame of the
//! compositor covers it. A client buffer is refused the plane while the
//! strip shows, as it would cover the rows.

use alloc::vec::Vec;

use nonos_gfx_serve::band::{Answer, Heed, Strip};
use nonos_gfx_serve::{Display, Shadow};
use nonos_gfx_wire::errno::EINVAL;
use nonos_gfx_wire::{Errno, Rect};

use super::frames::Frames;
use super::intel::Intel;
use super::plug::Plug;
use crate::engine::access::{Clock, Mmio};
use crate::engine::park::Park;
use crate::engine::scanout::Scanout;

/// Pixels written by one `Frames::put`, so a row goes out in a few calls.
const RUN: usize = 256;

/// The strip last handed and its rows, `Strip::words_for` the width.
pub struct Consent {
    pub strip: Strip,
    pub px: Vec<u32>,
    /// The generation of output 0 the rows were handed for; another may
    /// have drawn the surfaces whole, so the kernel hands them again.
    generation: u32,
    /// Laid by the next flush whatever it copies.
    pub due: bool,
}

impl Consent {
    /// Whether a flush of `rects` onto `s` lays the rows. Rows painted for
    /// another size wait for the next turn and refuse no frame.
    pub fn lays(&self, rects: &[Rect], s: &Scanout) -> bool {
        let fits = (self.strip.width, self.strip.height) == (s.width, s.height);
        fits && self.strip.shown && (self.due || self.strip.reached(rects))
    }

    /// The rows into surface `frame` of scanout `s`.
    pub fn lay<F: Frames>(&self, f: &mut F, frame: usize, s: &Scanout) -> Result<(), Errno> {
        let (st, stride) = (&self.strip, s.stride);
        let width = st.width as usize;
        if (st.width, st.height) != (s.width, s.height) || st.words() > self.px.len() || width == 0
        {
            return Err(EINVAL);
        }
        let mut bytes = [0u8; RUN * 4];
        for (i, row) in self.px.chunks_exact(width).take(st.rect().height as usize).enumerate() {
            let mut at = (st.top as usize + i).checked_mul(stride as usize).ok_or(EINVAL)?;
            for run in row.chunks(RUN) {
                let out = bytes.get_mut(..run.len() * 4).ok_or(EINVAL)?;
                for (px, b) in run.iter().zip(out.chunks_exact_mut(4)) {
                    b.copy_from_slice(&px.to_le_bytes());
                }
                if !f.put(frame, at, out) {
                    return Err(EINVAL);
                }
                at += out.len();
            }
        }
        Ok(())
    }
}

impl<M: Mmio, F: Frames, C: Clock, P: Park> Intel<M, F, C, P> {
    /// The size of output 0, whether the kernel is to hand the rows again,
    /// and the buffer it writes them into. None while output 0 is dark or
    /// there is no room for the rows, and the kernel then hands nothing.
    pub fn consent_rows(&mut self) -> Option<(u32, u32, bool, &mut [u32])> {
        let h = self.heads.first()?.as_ref().filter(|h| h.plug == Plug::In)?;
        let (w, ht, generation) = (h.scan.width, h.scan.height, h.generation);
        let kept = self.consent.as_ref().map(|k| (k.strip.width, k.strip.height, k.generation));
        if kept.is_none_or(|(kw, kh, _)| (kw, kh) != (w, ht)) {
            let mut px = Vec::new();
            px.try_reserve_exact(Strip::words_for(w)).ok()?;
            px.resize(Strip::words_for(w), 0);
            self.consent = Some(Consent { strip: Strip::new(w, ht), px, generation, due: false });
        }
        let k = self.consent.as_mut()?;
        let again = kept != Some((w, ht, generation));
        k.generation = generation;
        Some((w, ht, again, &mut k.px))
    }

    /// What the kernel answered: lay the rows, or show the picture again
    /// where they were. A flip that fails leaves them due for the next.
    pub fn consent_heed(&mut self, a: Answer, shadow: &Shadow) {
        let Some(k) = self.consent.as_mut() else { return };
        let rects = match k.strip.heed(a) {
            Heed::Nothing => return,
            Heed::Lay => {
                k.due = true;
                None
            }
            Heed::Restore(rect) => Some(rect),
        };
        let _ = self.flush(0, rects.as_slice(), shadow);
    }

    /// Whether the strip shows on `output`.
    pub fn consent_shown(&self, output: u16) -> bool {
        output == 0 && self.consent.as_ref().is_some_and(|k| k.strip.shown)
    }
}
