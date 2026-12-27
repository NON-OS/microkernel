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

//! The reach once the client refuses a device: a keyboard where it looks
//! for a touchpad's mate, a sensor hub. The refused device leaves the reach
//! for the rest of the session, and the reach falls back to the devices
//! declared on the controller at the bind that are left, so the other
//! device on a shared bus is still named and driven. It never holds an
//! address the bind did not keep, and a refused one never comes back.

use super::reach::Reach;

impl Reach {
    /// `self` with every address of `gone` taken out.
    pub fn without(&self, gone: &Reach) -> Reach {
        Reach::declared(self.pairs().filter(|&(a, _)| !gone.allows(a)))
    }

    /// `self` with `addr` and its register `reg` added, within the bound
    /// on addresses kept.
    pub fn with(&self, addr: u8, reg: u16) -> Reach {
        Reach::declared(self.pairs().chain(core::iter::once((addr, reg))))
    }
}
