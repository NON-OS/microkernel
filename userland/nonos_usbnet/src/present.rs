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

//! Whether a device is still in its port, for a driver whose own look is at
//! the notification endpoint. That endpoint says nothing for hours, so its
//! silence is no answer. A device that failed a look, or has no such
//! endpoint, is asked GET_STATUS, as Linux v6.12 asks a device after a
//! resume whether it is still there (drivers/usb/core/hub.c,
//! finish_port_resume). A STALL is an answer too.

use crate::bus::Bus;
use crate::setup::Setup;
use crate::xhci::E_PIPE;

#[derive(Default)]
pub struct Present {
    /// The last request went unanswered: silence will not do now.
    doubt: bool,
}

impl Present {
    /// What a look says of the device: `Some(true)` something came,
    /// `Some(false)` nothing did, `None` it failed or there was nothing to
    /// look at. The answer is `None` while nothing is known.
    pub fn after<B: Bus>(&mut self, bus: &mut B, came: Option<bool>) -> Option<Result<(), i32>> {
        let said = match came {
            Some(true) => Ok(()),
            Some(false) if !self.doubt => return None,
            _ => asked(bus),
        };
        self.doubt = said.is_err();
        Some(said)
    }
}

fn asked<B: Bus>(bus: &mut B) -> Result<(), i32> {
    match bus.control_in(Setup::device_status(), &mut [0u8; 2]) {
        Ok(_) | Err(E_PIPE) => Ok(()),
        Err(e) => Err(e),
    }
}
