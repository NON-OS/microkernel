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

//! DECSCA and the selective erases it steers. `CSI 1 " q` makes what is
//! written from then on protected and `CSI 0 " q` or `CSI 2 " q` ends it;
//! DECSED (`CSI ? J`) and DECSEL (`CSI ? K`) then blank only what is not
//! protected, over the same span ED and EL take. ED, EL and the rest erase
//! protected cells as any other, as on a VT220.

use super::state::Term;
use crate::cell::attr::PROTECT;

impl Term {
    /// DECSCA: 1 protects what the pen writes next; 0 and 2 stop it.
    pub(super) fn set_protect(&mut self, ps: u16) {
        let pen = &mut self.scr().cur.pen;
        match ps {
            1 => pen.attr |= PROTECT,
            0 | 2 => pen.attr &= !PROTECT,
            _ => {}
        }
    }

    /// DECSEL: EL's span, its protected cells kept.
    pub(super) fn selective_erase_in_line(&mut self, mode: u16) {
        let cols = self.cols;
        let scr = self.scr();
        let (x, y) = (scr.cur.x, scr.cur.y);
        let blank = scr.blank();
        let line = &mut scr.lines[y];
        match mode {
            0 => line.erase_unprotected(x, cols, blank),
            1 => line.erase_unprotected(0, x + 1, blank),
            2 => line.erase_unprotected(0, cols, blank),
            _ => return,
        }
        self.touch(y);
    }

    /// DECSED: ED's span, its protected cells kept. The history is not the
    /// screen's to erase selectively, so mode 3 does nothing here.
    pub(super) fn selective_erase_display(&mut self, mode: u16) {
        let (cols, rows) = (self.cols, self.rows);
        let scr = self.scr();
        let (x, y) = (scr.cur.x, scr.cur.y);
        let blank = scr.blank();
        let keep = |line: &mut crate::line::Line| line.erase_unprotected(0, cols, blank);
        match mode {
            0 => {
                scr.lines[y].erase_unprotected(x, cols, blank);
                scr.lines[y + 1..rows].iter_mut().for_each(keep);
            }
            1 => {
                scr.lines[..y].iter_mut().for_each(keep);
                scr.lines[y].erase_unprotected(0, x + 1, blank);
            }
            2 => scr.lines.iter_mut().for_each(keep),
            _ => return,
        }
        self.touch_all();
    }
}
