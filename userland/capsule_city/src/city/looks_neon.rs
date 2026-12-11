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
//! The Neon look graded at its own size: its picture is a quarter or less of
//! the pixels of the screen, so the grade inks and trails that and the scale-up
//! lays the scanline over odd rows as it writes them. What reaches the screen
//! is the frame graded whole (city_proofs frames/neon_grade.rs).

use nonos_city::Renderer;
use nonos_toolkit::design::city_theme::{CityTheme, CITY_THEMES};

use super::grade::Grade;
use super::looks::{Look, Looks, NEON_OUT};

impl Default for Looks {
    fn default() -> Looks {
        let (model, neon, grade) = (Renderer::default(), Default::default(), Grade::default());
        Looks { model, neon, out: NEON_OUT, grade, tone: (0, true) }
    }
}

impl Grade {
    /// `pic`, `w` by `h`, graded as `apply` grades it but for the scanline,
    /// which the scale-up lays over odd screen rows; the frame is then
    /// graded, and the next `apply` leaves it.
    pub fn small(
        &mut self,
        theme: &CityTheme,
        pic: &[u32],
        (w, h): (usize, usize),
        moving: bool,
    ) -> &[u32] {
        let mut copy = core::mem::take(&mut self.copy);
        copy.clear();
        copy.extend_from_slice(&pic[..w * h]);
        let flat = CityTheme { scanline: 0, ..*theme };
        self.apply(&flat, (&mut copy, w), (w as u32, h as u32), moving);
        (self.copy, self.done) = (copy, true);
        &self.copy
    }
}

impl Looks {
    /// This frame direction, whether its decoration moves, and the heap
    /// the caches may take (None: no bound), as `budget` gives it.
    pub fn before(&mut self, theme: usize, moving: bool, room: Option<usize>) {
        (self.tone, self.grade.room, self.neon.kept.room) = ((theme, moving), room, room);
    }

    /// Let go the layer of the model while a neon look shows. The neon city
    /// buffers are kept while another look shows, because each is a block
    /// the size of its picture and a heap that let them go and then held
    /// other blocks may have no run that large left when a neon look comes
    /// back; its kept towers, sized to the room of the heap, go.
    pub(super) fn keep_only(&mut self, look: Look) {
        if matches!(look, Look::Neon | Look::Ascii) {
            if self.model.layer_bytes() > 0 {
                self.model = Renderer::default();
            }
        } else if self.neon.kept.bytes() > 0 {
            self.neon.kept = Default::default();
        }
    }

    /// The Neon picture graded at its size and laid `k` times larger at
    /// `off` into the `w` by `h` screen.
    pub(super) fn present_neon(
        &mut self,
        at: (&mut [u32], usize),
        (w, h): (usize, usize),
        off: (usize, usize),
        k: usize,
    ) {
        let theme = &CITY_THEMES[self.tone.0 % CITY_THEMES.len()];
        let size = (self.neon.g.w, self.neon.g.h);
        let pic = self.grade.small(theme, &self.neon.out, size, self.tone.1);
        self.neon.present_from(pic, at, (w, h), off, k, 256 - theme.scanline);
    }
}
