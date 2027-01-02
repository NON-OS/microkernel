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

//! The keyboard asked for once more. Linux enables no interface before STM is
//! ready (dockchannel-hid.c, AsahiLinux/linux at 7ca6b7fb9274), so a firmware
//! may refuse one that comes sooner, or leave it unanswered. Pure.

use super::dchid_start::Start;
use super::dchid_start_types::{Phase, StartError};

impl Start {
    /// Enable the keyboard a second time, and no third, when its enable
    /// failed and STM is ready.
    pub(super) fn enable_again(&mut self) -> Result<(), StartError> {
        let at = |name: &[u8], phase| {
            self.ifaces.iter().position(|i| i.is_some_and(|i| i.name() == name && i.phase == phase))
        };
        let (Some(_), Some(i)) = (at(b"stm", Phase::Ready), at(b"keyboard", Phase::Failed)) else {
            return Ok(());
        };
        if core::mem::replace(&mut self.again, true) {
            return Ok(());
        }
        self.unanswered &= !(1 << i);
        self.enable(i as u8)
    }
}
