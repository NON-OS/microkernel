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

//! The street's signs of work: the hotel's sign burns with the apps open on
//! the machine, the rooms it lets, dim with none taken; the jobs board east
//! of the market blinks its brackets and runs its lights while the
//! console's tab has jobs running, and stands blank and still with none;
//! across its screen runs the command of the job it shows (`ticker`).

use crate::canvas::{Pen, PLAIN};
use crate::props::put;
use crate::spot::{place, Spot};
use crate::Renderer;

/// The hotel's sign with no rooms let, and how much each app open adds,
/// in 256ths, up to `FULL` apps. The Terminal is itself an app, so one
/// open is the usual and must read as lit; a second fills the sign.
const VACANT: u16 = 96;
const PER_APP: u16 = 84;
const FULL: u8 = 2;
/// The board's blinks a second while jobs run.
const BLINK: f32 = 2.0;
/// The frames of the board's screen with its brackets lit, and blank.
const BRACKETS: usize = 0;
const BLANK: usize = 2;

/// How bright the hotel's sign burns with `apps` open, in 256ths.
pub fn hotel_bright(apps: u8) -> u16 {
    if apps == 0 {
        VACANT
    } else {
        (VACANT + PER_APP * apps.min(FULL) as u16).min(256)
    }
}

impl Renderer {
    pub(crate) fn draw_work(&mut self, jobs: u8, apps: u8, cam: i64, g: i64) {
        let (a, c, t) = (&self.art, &mut self.canvas, self.t);
        let lit = Pen { bright: hotel_bright(apps), ..PLAIN };
        put(c, &a.hotel, place(Spot::Door), 96, lit, cam, g);
        let at = place(Spot::Board);
        let on = ((t * BLINK) as usize).is_multiple_of(2);
        let screen = if jobs > 0 && on { BRACKETS } else { BLANK };
        put(c, &a.board, at, a.board.h as i64, Pen { frame: screen, ..PLAIN }, cam, g);
        let chase = if jobs > 0 { (t * 6.0) as usize % 4 } else { 0 };
        let busy = Pen { frame: chase, bright: if jobs > 0 { 256 } else { 110 }, ..PLAIN };
        put(c, &a.busy, at, a.board.h as i64 + a.busy.h as i64 + 2, busy, cam, g);
        if jobs > 0 {
            self.draw_ticker(cam, g);
        }
    }
}
