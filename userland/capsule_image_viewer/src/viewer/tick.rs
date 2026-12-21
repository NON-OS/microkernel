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
//! The ink of the duration beside a command block.
//! What each tick does: open a file handed over, list the store once for the
//! gallery and decode its thumbnails one at a time, and step the slideshow.

use crate::viewer::gallery::{scan, thumbs};
use crate::viewer::load;
use crate::viewer::state::{Mode, ViewerState};
use nonos_libc::mk_time_millis;

/// One tick for the viewer, true when the window has to repaint.
pub(crate) fn tick(st: &mut ViewerState) -> bool {
    if crate::viewer::arg::poll_open(st) {
        st.mode = Mode::Single;
        return true;
    }
    match st.mode {
        Mode::Gallery => {
            if !st.gallery.scanned {
                let (paths, error) = match scan::scan(st.owner_pid) {
                    Ok(paths) => (paths, None),
                    Err(e) => (alloc::vec::Vec::new(), Some(e)),
                };
                st.gallery.entries = paths.into_iter().map(mk_entry).collect();
                st.gallery.scan_error = error;
                // Marked done either way. Setting this only when something
                // was found meant an empty gallery rescanned the whole
                // filesystem every tick, forever, asking for a repaint each
                // time. One repaint now, so "Looking for images..." gives
                // way to the tiles, "No images found" or why the store
                // could not be listed.
                st.gallery.scanned = true;
                return true;
            }
            let (w, h) = (st.view_w, st.view_h);
            thumbs::decode_next(&mut st.gallery, st.owner_pid, w, h)
        }
        Mode::Single => {
            if st.slideshow_on {
                let now = now_ms();
                if now.saturating_sub(st.last_advance_ms) >= st.interval_ms {
                    load::step(st, 1);
                    st.last_advance_ms = now;
                    return true;
                }
            }
            false
        }
    }
}

pub(crate) fn now_ms() -> u64 {
    mk_time_millis().max(0) as u64
}

fn mk_entry(path: alloc::string::String) -> crate::viewer::gallery::state::Entry {
    crate::viewer::gallery::state::Entry { path, thumb: None, tw: 0, th: 0, failed: false }
}
