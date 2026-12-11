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

//! Channel 2 gate and PC speaker control through system control port B:
//! gate enable, output read, and speaker off.

use super::io::{inb, outb};
use super::{ports, system_control};

pub(super) fn enable_channel2_gate() {
    // SAFETY: Writing to system control port to enable channel 2 gate.
    unsafe {
        let control = inb(ports::SYSTEM_CONTROL_B);
        outb(ports::SYSTEM_CONTROL_B, control | system_control::TIMER2_GATE);
    }
}

pub(super) fn get_channel2_output() -> bool {
    // SAFETY: Reading system control port to check channel 2 output.
    unsafe { (inb(ports::SYSTEM_CONTROL_B) & system_control::TIMER2_OUTPUT) != 0 }
}

pub(super) fn disable_speaker() {
    // SAFETY: Writing to system control port to disable speaker.
    unsafe {
        let control = inb(ports::SYSTEM_CONTROL_B);
        outb(
            ports::SYSTEM_CONTROL_B,
            control & !(system_control::SPEAKER_ENABLE | system_control::TIMER2_GATE),
        );
    }
}
