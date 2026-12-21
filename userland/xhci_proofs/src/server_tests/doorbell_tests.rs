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

//! A doorbell write caught half landed is left for the next look, never
//! taken for a target and cleared: the model reads the window a byte at a
//! time, and a bulk IN whose doorbell was cleared that way waited out the
//! driver's five seconds under load. A whole write is taken once.

use super::hc_device::{rung, IDLE};
use crate::conformance::model::{controller, DOORBELL};

const SLOT: u8 = 2;

#[test]
fn a_doorbell_caught_half_written_is_read_again_whole() {
    let bar = controller(0);
    let at = DOORBELL + 4 * SLOT as usize;
    // DCI 3 landing over IDLE after one, two or three bytes were read.
    for torn in [0x0000_00FF, 0x0000_FFFF, 0x00FF_FFFF] {
        bar.present32(at, torn);
        assert_eq!(rung(&bar, SLOT), None, "{torn:#010x} was taken");
        assert_eq!(bar.wrote32(at), torn, "{torn:#010x} was cleared");
    }
    bar.present32(at, 3);
    assert_eq!(rung(&bar, SLOT), Some(3));
    assert_eq!(bar.wrote32(at), IDLE, "a taken doorbell is cleared");
    assert_eq!(rung(&bar, SLOT), None, "one write rang twice");
}

#[test]
fn the_command_doorbell_written_zero_is_rung() {
    let bar = controller(0);
    bar.present32(DOORBELL, IDLE);
    assert_eq!(rung(&bar, 0), None);
    bar.present32(DOORBELL, 0);
    assert_eq!(rung(&bar, 0), Some(0));
}
