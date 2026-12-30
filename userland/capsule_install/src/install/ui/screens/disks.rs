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

//! The disks, one row each: name, size, and what is on it now. A driver
//! that did not answer, or a controller no driver serves, gets a row too,
//! so the list says everything the machine has rather than everything that
//! worked. With nothing to install to, the screen says why when it can
//! tell, and that it is looking again.

use alloc::vec::Vec;

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::ink::{width, Style};
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::rows::{Row, Rows};
use nonos_brand::screen::scroll;
use nonos_brand::screen::theme::{FG, HINT};
use nonos_brand::screen::wrap::wrap;

use super::disk_rows::{said, Said};
use super::section::section;
use crate::install::state::State;
use crate::install::survey::watching;

const NO_DISK: &str = "No driver is serving a disk yet, so there is nowhere to install for now.";
const CONNECT: &str = "This list looks again every two seconds, and R looks now: a disk whose driver comes up late appears here without a restart. If none does, check that an NVMe or SATA disk is fitted and enabled in the firmware setup.";
pub const RAID: &str = "Intel RST/VMD is on: set the BIOS storage mode to AHCI (or turn VMD off), then start from this stick again.";
const RAID_WHY: &str = "With it on, the disks sit behind a RAID controller NØNOS has no driver for. A Windows already on this computer may need switching to AHCI first, or it will not start after the change.";
const WATCHING: &str = "Looking again every two seconds. R looks now.";
pub const NOTE: &str = "The disk you choose is erased completely, unless it holds a NØNOS you update. The stick you started from cannot be chosen.";

pub fn paint(state: &State, cv: &mut Canvas) {
    let l = cv.l;
    if state.disks.is_empty() {
        let [first, second] = match state.raid {
            true => [("Storage mode", RAID), ("Why", RAID_WHY)],
            false => [("No disk", NO_DISK), ("What to do", CONNECT)],
        };
        let y = section(cv, l.body_y, first.0, first.1, FG);
        section(cv, y, second.0, second.1, HINT);
        return;
    }
    let mut notes = Vec::new();
    notes.extend(state.raid.then_some((RAID, FG)));
    notes.extend(watching(state).then_some((WATCHING, HINT)));
    notes.push((NOTE, HINT));
    let lines = |s: &str| wrap(s, l.col_w, |s| width(&l, s, Style::Hint)).len() as u32;
    let tall = notes.iter().map(|(s, _)| lines(s)).sum::<u32>() * Style::Hint.step(&l);

    let said: Vec<_> = state.disks.iter().map(said).collect();
    let rows: Vec<Row> = said.iter().map(Said::row).collect();
    let at = Rows { open: true, ..Rows::column(&l) };
    let room = (l.body_end - l.body_y).saturating_sub(tall + l.gap);
    let mut y = scroll::draw(cv, &at, &rows, state.selected, room).end + l.gap;
    for (note, colour) in notes {
        y = flow(cv, (l.col_x, y), l.col_w, note, Style::Hint, colour);
    }
}
