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

//! Starting one of the endpoints of the coprocessor once the session runs,
//! as Linux `apple_rtkit_start_ep` does: only an application endpoint
//! (0x20 and up) the coprocessor announced in its endpoint map, and each
//! once, which `Session::app_started` keeps as one bit each. The SMC
//! endpoint 0x20 is started so.

use super::asc_mailbox::AscRegs;
use super::rtkit::{ep, start_endpoint};
use super::rtkit_session::{Session, SessionError};

impl<R: AscRegs> Session<R> {
    pub fn start_app(&mut self, endpoint: u8) -> Result<(), SessionError> {
        if !self.running() {
            return Err(SessionError::Stopped);
        }
        if endpoint < ep::APP_FIRST || !self.boot.endpoints.has(endpoint) {
            return Err(SessionError::Unannounced(endpoint));
        }
        let (word, bit) = (usize::from(endpoint / 32), 1u32 << (endpoint % 32));
        if self.app_started[word] & bit != 0 {
            return Ok(());
        }
        self.send(start_endpoint(endpoint))?;
        self.app_started[word] |= bit;
        Ok(())
    }
}
