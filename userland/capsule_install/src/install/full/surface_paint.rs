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

/* Drawing a frame, putting on the overlay what it changed, and the picture. */

use nonos_app_skeleton::clients::compositor::damage_commit;
use nonos_brand::pictures;
use nonos_brand::screen::row_bands::{copy_changed, Bands};

use super::surface::Surface;

impl Surface {
    fn words(&self) -> usize {
        self.width as usize * self.height as usize
    }

    /// The buffer the next frame is drawn in.
    pub(super) fn frame(&mut self) -> &mut [u32] {
        let at = if self.back != 0 { self.back } else { self.base };
        // SAFETY: `open` mapped `width * 4 * height` bytes at `base`, and as
        // many at `back` when it is not 0: `words` u32s each, kept for the
        // run of the installer. The slice borrows the surface, so no other
        // is made from it meanwhile.
        unsafe { core::slice::from_raw_parts_mut(at as *mut u32, self.words()) }
    }

    /// Put the frame on the screen and commit the rows it changed, or all of
    /// them after a commit that failed.
    pub(super) fn show(&mut self, request_id: u32) {
        let (w, rows) = (self.width as usize, self.height as usize);
        let bands = if self.back == 0 {
            Bands::whole(rows)
        } else {
            // SAFETY: as in `frame`; the two are separate mappings, so the
            // slices do not alias, and the compositor only reads `base`.
            let (shown, drawn) = unsafe {
                (
                    core::slice::from_raw_parts_mut(self.base as *mut u32, self.words()),
                    core::slice::from_raw_parts(self.back as *const u32, self.words()),
                )
            };
            copy_changed(shown, drawn, w, w)
        };
        let (compositor, width) = (self.compositor, self.width);
        self.commits.send(bands, rows, |b| {
            damage_commit(compositor, request_id, 0, b.y as u32, width, b.rows as u32).is_ok()
        });
    }

    /// Read the picture once the store of this boot has loaded; true when
    /// there is one now, so the screen is drawn again.
    pub(super) fn read_art(&mut self) -> bool {
        if !self.art_due || !pictures::settled() {
            return false;
        }
        self.art_due = false;
        self.art = pictures::backdrop(self.width as usize, self.width, self.height);
        self.art.is_some()
    }
}
