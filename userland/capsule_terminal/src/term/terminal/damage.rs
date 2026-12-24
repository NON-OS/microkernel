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

//! A key that changed the input line and nothing else repaints the input row
//! alone: the frame reports that row as its damage and paints only it,
//! rather than redrawing the whole window for every key. Anything else on screen that
//! moved (a block, the scrollback, a panel, a mode, the tab, the size) makes
//! the fingerprint differ, and the frame is drawn whole. A tick that changed
//! the splash uptime row and nothing else reports that row the same way.

use nonos_app_skeleton::PaintBuffer;

use super::types::Terminal;
use crate::layout::Rect;
use crate::paint::draw_input_line::draw_input_line;
use crate::paint::metrics::Metrics;
use crate::term::theme::choice;

impl Terminal {
    /// Everything the frame draws besides the line itself.
    pub(super) fn frame_key(&self) -> [usize; 13] {
        let s = self.cur_ref();
        let vt = &s.scrollback.vt;
        let open = (s.search.is_some() as usize) | (s.find.is_some() as usize) << 1;
        let more = (s.theme_pick.is_some() as usize) | (self.palette.open as usize) << 1;
        [
            self.active,
            self.split.map_or(usize::MAX, |i| i),
            s.blocks.len(),
            vt.history_len(),
            vt.view_offset(),
            // Ctrl+L empties a screen without history and moves nothing above.
            s.scrollback.fed as usize,
            open | more << 2 | (s.fg_running as usize) << 4 | (s.fresh as usize) << 5,
            s.completions.len() | (s.sel.is_some() as usize) << 16,
            self.theme as usize | (choice::key(self.theme).1 as usize) << 16,
            self.font_scale as usize,
            self.dropped as usize,
            s.last_status as usize,
            self.prefs.rails as usize,
        ]
    }

    /// The input row while the last key changed only the line; it is the
    /// next frame damage, and that frame paints the row alone.
    pub(super) fn take_damage_inner(&mut self) -> Option<Rect> {
        let line = core::mem::take(&mut self.line_only) && self.split.is_none();
        let uptime = core::mem::take(&mut self.uptime_only) && self.split.is_none();
        if line {
            let row = self.layout.map(|l| l.input)?;
            self.partial = true;
            return Some(row);
        }
        // Drawn whole, so the buffer holds a complete picture; the row alone
        // is presented (uptime_row.rs).
        let row = self.cur_ref().uptime_row.get();
        super::uptime_row::uptime_damage(uptime, self.whole_owed, row)
    }

    /// Paint the input row alone, when the frame was asked for that; false
    /// when the frame is to be drawn whole.
    pub(super) fn paint_line_only(&mut self, fb: &mut PaintBuffer) -> bool {
        // A row-only frame landing on a buffer a recent whole present left out
        // of date: draw the whole content (the caller still presents only the
        // row) so the buffer holds a complete frame, rather than a stale body
        // under a fresh row that shows through when the compositor reads it.
        if self.partial && self.whole_refresh > 0 {
            self.whole_refresh -= 1;
            self.partial = false;
            return false;
        }
        let Some(l) = self.layout.filter(|_| core::mem::take(&mut self.partial)) else {
            return false;
        };
        let theme = choice::resolve(self.theme).0;
        let m = Metrics::new(fb, self.font_scale);
        draw_input_line(self.cur_ref(), fb, l.input, m, &theme);
        true
    }
}
