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

//! The parts of the wipe on the recording machine: each is one step, and the
//! one the rig names fails.

use super::end_order::Machine;
use super::machine::Host;
use super::wipe_order::Parts;

impl Parts for Host {
    fn devices(&mut self) -> bool {
        self.part("devices")
    }
    fn volume_key(&mut self) -> bool {
        self.part("volume key")
    }
    fn key_vault(&mut self) -> bool {
        self.part("key vault")
    }
    fn dma_frames(&mut self) -> bool {
        self.part("dma")
    }
    fn boot_frame(&mut self) -> bool {
        self.part("frame")
    }
    fn user_spaces(&mut self, halted: bool) -> bool {
        self.part(if halted { "spaces" } else { "spaces, tried" })
    }
    fn process_ranges(&mut self) -> bool {
        self.part("ranges")
    }
    fn kernel_stacks(&mut self) -> bool {
        self.part("stacks")
    }
    fn names(&mut self) -> bool {
        self.part("names")
    }
    fn log(&mut self) -> bool {
        self.part("log")
    }
    fn serial_tail(&mut self) -> bool {
        self.part("tail")
    }
    fn heap(&mut self) -> bool {
        self.part("heap")
    }
    fn say(&mut self, line: &'static [u8]) {
        Machine::say(self, line);
    }
}
