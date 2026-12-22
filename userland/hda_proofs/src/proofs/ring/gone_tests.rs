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

//! A controller gone from the bus reads all ones: a response write pointer
//! of 0xFFFF is no pointer, and nothing already in the ring is taken as the
//! answer of a codec.

use super::{link_on, ANSWER, TO_0};
use crate::constants::RIRBWP;
use crate::model::{rings, window};

#[test]
fn a_controller_reading_all_ones_gives_no_answer() {
    let bar = window();
    let (corb, rirb) = rings(ANSWER);
    let mut link = link_on(&bar, corb.base(), rirb.base());
    bar.present16(RIRBWP as usize, 0xffff);
    assert!(link.send(TO_0).is_err(), "a stale slot read as codec 0's answer");
}
