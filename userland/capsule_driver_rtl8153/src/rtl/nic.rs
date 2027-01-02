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

//! A bound chip as the frame service calls it (state.rs holds it).

use nonos_usbnet::{Bus, Nic, Taken};

use super::pause::Pause;
use super::receive::recv;
use super::state::Rtl;
use super::tx::send;
use super::watch::watch;

impl<B: Bus + Pause> Nic for Rtl<B> {
    fn mac(&self) -> [u8; 6] {
        self.mac
    }

    /// The drawn address is in the chip's address register (station.rs).
    fn taken(&self) -> Taken {
        Taken::Programmed
    }

    fn link_up(&self) -> bool {
        self.link
    }

    fn send(&mut self, frame: &[u8]) -> Result<(), i32> {
        send(self, frame)
    }

    fn recv(&mut self, out: &mut [u8]) -> Result<Option<usize>, i32> {
        recv(self, out)
    }

    fn look(&mut self) -> Option<Result<(), i32>> {
        watch(self)
    }
}
